pub(crate) use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FloodFillRunStats {
    pub(crate) filled_pixels: u32,
    pub(crate) queue_high_water: usize,
}

impl From<FloodFillRunStats> for FloodFillDiagnostics {
    fn from(value: FloodFillRunStats) -> Self {
        Self {
            filled_pixels: value.filled_pixels,
            queue_high_water: value.queue_high_water,
        }
    }
}

pub(crate) fn seeded_flood_fill(
    mask: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    fill: u8,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
    let descriptor = mask.as_frame().descriptor();
    let roi = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: descriptor.width,
        height: descriptor.height,
    };
    seeded_flood_fill_roi(mask, seed_x, seed_y, roi, fill, scratch)
}

pub(crate) fn seeded_flood_fill_roi(
    mask: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    roi: eidos_frame::FrameRoi,
    fill: u8,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let _ = roi_view(mask.as_frame(), roi)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let seed_x = seed_x as usize;
    let seed_y = seed_y as usize;
    let x_min = roi.x as usize;
    let y_min = roi.y as usize;
    let x_end = roi.x.saturating_add(roi.width) as usize;
    let y_end = roi.y.saturating_add(roi.height) as usize;
    if seed_x < x_min || seed_x >= x_end || seed_y < y_min || seed_y >= y_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed is outside ROI bounds",
        });
    }
    let seed_row = rows.row(seed_y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill seed row is outside mask data",
    })?;
    let target_on = seed_row.data()[seed_x] != 0;
    let fill_value = if fill == 0 { 0 } else { 255 };
    if target_on == (fill_value != 0) {
        return Ok(FloodFillRunStats::default());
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

        while left > x_min
            && mark_matching_mask_in_place(data, stride, left - 1, y, target_on, fill_value)
        {
            left -= 1;
            filled = filled.saturating_add(1);
        }
        while right + 1 < x_end
            && mark_matching_mask_in_place(data, stride, right + 1, y, target_on, fill_value)
        {
            right += 1;
            filled = filled.saturating_add(1);
        }

        if y > y_min {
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
        if y + 1 < y_end {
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

    Ok(FloodFillRunStats {
        filled_pixels: filled,
        queue_high_water: queue.len(),
    })
}

pub(crate) fn seeded_flood_fill_output(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    mode: FloodFillOutputMode,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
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
    let visited_len = flood_bitset_len(width, height);
    let (visited, queue) = scratch
        .named_bytes_and_u32_stack_buffer("seeded-flood-fill-output-visited-bitset", visited_len);
    visited.fill(0);
    let stride = flood_bitset_stride(width);
    let mut filled = 0u32;
    if enqueue_matching_mask_bitset(
        rows, width, visited, stride, queue, seed_x, seed_y, target_on,
    )? {
        filled = 1;
    }
    filled = filled.saturating_add(flood_mask_region_to_bitset(
        rows, width, height, visited, stride, queue, target_on,
    )?);
    write_flood_output_from_mask_bitset(rows, dst, width, visited, stride, mode)?;
    Ok(FloodFillRunStats {
        filled_pixels: filled,
        queue_high_water: queue.len(),
    })
}

pub(crate) fn tolerance_luma_flood_fill(
    src: &eidos_core::FrameLease,
    dst: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    config: LumaFloodFillConfig,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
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
    let visited_len = flood_bitset_len(width, height);
    let (visited, queue) =
        scratch.named_bytes_and_u32_stack_buffer("luma-flood-fill-visited-bitset", visited_len);
    visited.fill(0);
    let stride = flood_bitset_stride(width);
    let mut filled = 0u32;
    if enqueue_matching_luma_bitset(
        rows,
        width,
        visited,
        stride,
        queue,
        seed_x,
        seed_y,
        seed_value,
        config.tolerance,
    )? {
        filled = 1;
    }
    filled = filled.saturating_add(flood_luma_region_to_bitset(
        rows,
        width,
        height,
        visited,
        stride,
        queue,
        seed_value,
        config.tolerance,
    )?);
    write_flood_output_from_luma_bitset(rows, dst, width, visited, stride, config.output)?;
    Ok(FloodFillRunStats {
        filled_pixels: filled,
        queue_high_water: queue.len(),
    })
}

pub(crate) fn seeded_flood_fill_output_mask(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    target_on: bool,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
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
    Ok(FloodFillRunStats {
        filled_pixels: filled,
        queue_high_water: queue.len(),
    })
}

pub(crate) fn tolerance_luma_flood_fill_mask(
    rows: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    seed_value: u8,
    tolerance: u8,
    scratch: &mut Scratch,
) -> EidosResult<FloodFillRunStats> {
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
    Ok(FloodFillRunStats {
        filled_pixels: filled,
        queue_high_water: queue.len(),
    })
}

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

pub(crate) fn flood_mask_region_to_bitset(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    visited: &mut [u8],
    bitset_stride: usize,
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
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "flood fill row is outside mask data",
            })?;
            let src_data = row.data();

            while left > 0 {
                let next = left - 1;
                if flood_bitset_get(visited, bitset_stride, next, y) {
                    left = next;
                } else if mark_matching_mask_bitset_row(
                    src_data,
                    visited,
                    bitset_stride,
                    next,
                    y,
                    target_on,
                ) {
                    filled = filled.saturating_add(1);
                    left = next;
                } else {
                    break;
                }
            }

            while right + 1 < width {
                let next = right + 1;
                if flood_bitset_get(visited, bitset_stride, next, y) {
                    right = next;
                } else if mark_matching_mask_bitset_row(
                    src_data,
                    visited,
                    bitset_stride,
                    next,
                    y,
                    target_on,
                ) {
                    filled = filled.saturating_add(1);
                    right = next;
                } else {
                    break;
                }
            }
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs_bitset(
                rows,
                width,
                visited,
                bitset_stride,
                queue,
                y - 1,
                left,
                right,
                target_on,
            )?);
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs_bitset(
                rows,
                width,
                visited,
                bitset_stride,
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

pub(crate) fn flood_luma_region_to_bitset(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    visited: &mut [u8],
    bitset_stride: usize,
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
            let row = rows.row(y)?;

            while left > 0 {
                let next = left - 1;
                if flood_bitset_get(visited, bitset_stride, next, y) {
                    left = next;
                } else if mark_matching_luma_bitset_row(
                    row,
                    visited,
                    bitset_stride,
                    next,
                    y,
                    seed_value,
                    tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    left = next;
                } else {
                    break;
                }
            }

            while right + 1 < width {
                let next = right + 1;
                if flood_bitset_get(visited, bitset_stride, next, y) {
                    right = next;
                } else if mark_matching_luma_bitset_row(
                    row,
                    visited,
                    bitset_stride,
                    next,
                    y,
                    seed_value,
                    tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    right = next;
                } else {
                    break;
                }
            }
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs_bitset(
                rows,
                width,
                visited,
                bitset_stride,
                queue,
                y - 1,
                left,
                right,
                seed_value,
                tolerance,
            )?);
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs_bitset(
                rows,
                width,
                visited,
                bitset_stride,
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
            row.data()[x] = if !flood_bitset_get(visited, bitset_stride, x, y) {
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
            row.data()[x] = if !flood_bitset_get(visited, bitset_stride, x, y) {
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

#[inline(always)]
fn enqueue_matching_mask_bitset(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    bitset_stride: usize,
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    target_on: bool,
) -> EidosResult<bool> {
    if flood_bitset_get(visited, bitset_stride, x, y) {
        return Ok(false);
    }
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill row is outside mask data",
    })?;
    if mark_matching_mask_bitset_row(row.data(), visited, bitset_stride, x, y, target_on) {
        queue.push((y * width + x) as u32);
        return Ok(true);
    }
    Ok(false)
}

#[inline(always)]
fn enqueue_matching_luma_bitset(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    visited: &mut [u8],
    bitset_stride: usize,
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<bool> {
    if flood_bitset_get(visited, bitset_stride, x, y) {
        return Ok(false);
    }
    let row = rows.row(y)?;
    if mark_matching_luma_bitset_row(row, visited, bitset_stride, x, y, seed_value, tolerance) {
        queue.push((y * width + x) as u32);
        return Ok(true);
    }
    Ok(false)
}

fn enqueue_mask_neighbor_runs_bitset(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    bitset_stride: usize,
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
    while x <= right {
        if mark_matching_mask_bitset_row(src_data, visited, bitset_stride, x, y, target_on) {
            queue.push((y * width + x) as u32);
            filled = filled.saturating_add(1);
            x += 1;
            while x <= right {
                if flood_bitset_get(visited, bitset_stride, x, y) {
                    x += 1;
                    continue;
                }
                if !mark_matching_mask_bitset_row(src_data, visited, bitset_stride, x, y, target_on)
                {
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

fn enqueue_luma_neighbor_runs_bitset(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    visited: &mut [u8],
    bitset_stride: usize,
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
    while x <= right {
        if mark_matching_luma_bitset_row(row, visited, bitset_stride, x, y, seed_value, tolerance) {
            queue.push((y * width + x) as u32);
            filled = filled.saturating_add(1);
            x += 1;
            while x <= right {
                if flood_bitset_get(visited, bitset_stride, x, y) {
                    x += 1;
                    continue;
                }
                if !mark_matching_luma_bitset_row(
                    row,
                    visited,
                    bitset_stride,
                    x,
                    y,
                    seed_value,
                    tolerance,
                ) {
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
fn mark_matching_mask_bitset_row(
    src_row: &[u8],
    visited: &mut [u8],
    bitset_stride: usize,
    x: usize,
    y: usize,
    target_on: bool,
) -> bool {
    if flood_bitset_get(visited, bitset_stride, x, y) {
        return false;
    }
    if (src_row[x] != 0) == target_on {
        flood_bitset_set(visited, bitset_stride, x, y);
        return true;
    }
    false
}

#[inline(always)]
fn mark_matching_luma_bitset_row(
    row: eidos_frame::LumaRow<'_>,
    visited: &mut [u8],
    bitset_stride: usize,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> bool {
    if flood_bitset_get(visited, bitset_stride, x, y) {
        return false;
    }
    if luma_row_value(row, x).abs_diff(seed_value) <= tolerance {
        flood_bitset_set(visited, bitset_stride, x, y);
        return true;
    }
    false
}

#[inline(always)]
fn flood_bitset_stride(width: usize) -> usize {
    width.saturating_add(7) / 8
}

#[inline(always)]
fn flood_bitset_len(width: usize, height: usize) -> usize {
    flood_bitset_stride(width).saturating_mul(height)
}

#[inline(always)]
fn flood_bitset_get(visited: &[u8], bitset_stride: usize, x: usize, y: usize) -> bool {
    let index = y * bitset_stride + (x >> 3);
    (visited[index] & (1u8 << (x & 7))) != 0
}

#[inline(always)]
fn flood_bitset_set(visited: &mut [u8], bitset_stride: usize, x: usize, y: usize) {
    let index = y * bitset_stride + (x >> 3);
    visited[index] |= 1u8 << (x & 7);
}
