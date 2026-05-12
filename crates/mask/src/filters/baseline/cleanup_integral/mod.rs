pub(crate) use super::*;
pub(crate) fn remove_small_noise(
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

pub(crate) fn reusable_background_mask<'a>(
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

pub(crate) fn remove_small_holes(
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

pub(crate) fn invert_binary_mask(mask: &mut MaskFrame) -> EidosResult<()> {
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

pub(crate) fn apply_hole_mask(mask: &mut MaskFrame, holes: &MaskFrame) -> EidosResult<()> {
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

pub(crate) fn enqueue_background(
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

pub(crate) fn validate_u32_queue_capacity(pixels: usize, reason: &'static str) -> EidosResult<()> {
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor { reason });
    }
    Ok(())
}

pub(crate) fn enqueue_matching_mask(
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
        } else {
            x += 1;
        }
    }
    filled
}

pub(crate) fn enqueue_matching_luma(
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
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b)) >> 8) as u8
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
