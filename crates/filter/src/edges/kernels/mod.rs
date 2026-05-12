use super::*;
use eidos_sampling::border_coord;
use std::sync::OnceLock;
pub(super) fn sobel_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if border == BorderMode::Clamp {
        return gradient_rows_clamp(src, dst, SOBEL_PLAN);
    }
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match sobel_pixel(border, src, width, height, x, y) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(super) fn gaussian_to_buffer(
    radius: u32,
    border: BorderMode,
    rows: LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    let kernel = gaussian_integer_kernel(radius as usize);
    let radius = radius as i32;
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    for y in 0..height {
        gaussian_horizontal_sum_row(
            border,
            rows,
            width,
            height,
            y as i32,
            radius,
            &kernel,
            &mut horizontal_sums[y * width..(y + 1) * width],
        )?;
    }
    let mut vertical_sums = vec![0u32; width];
    for y in 0..height {
        vertical_sums.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            let wy = kernel[(yy - (y as i32 - radius)) as usize];
            if yy < 0 || yy >= height as i32 {
                match border {
                    BorderMode::Constant(value) => {
                        let horizontal = u32::from(value)
                            .saturating_mul(kernel_sum)
                            .saturating_mul(wy);
                        for sum in vertical_sums.iter_mut().take(width) {
                            *sum = sum.saturating_add(horizontal);
                        }
                        continue;
                    }
                    BorderMode::Transparent => continue,
                    BorderMode::Skip
                    | BorderMode::Clamp
                    | BorderMode::Mirror
                    | BorderMode::Repeat
                    | BorderMode::Reflect101 => {}
                }
            }
            let row = gaussian_horizontal_row_for_y(border, horizontal_sums, width, height, yy)?;
            for (sum, horizontal) in vertical_sums.iter_mut().zip(row.iter()) {
                *sum = sum.saturating_add(horizontal.saturating_mul(wy));
            }
        }
        for x in 0..width {
            dst[y * width + x] = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
    }
    Ok(())
}

pub(super) fn gaussian_to_buffer_luma_clamp(
    radius: u32,
    src: &[u8],
    width: usize,
    height: usize,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u32>,
) {
    let kernel = gaussian_integer_kernel(radius as usize);
    let radius = radius as usize;
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    horizontal_sums.resize(width.saturating_mul(height), 0);

    for y in 0..height {
        let src_row = &src[y * width..(y + 1) * width];
        let out = &mut horizontal_sums[y * width..(y + 1) * width];
        for (x, sum) in out.iter_mut().enumerate() {
            let mut horizontal = 0u32;
            for (k, weight) in kernel.iter().enumerate() {
                let offset = k as isize - radius as isize;
                let xx = x.saturating_add_signed(offset).min(width.saturating_sub(1));
                horizontal =
                    horizontal.saturating_add(u32::from(src_row[xx]).saturating_mul(*weight));
            }
            *sum = horizontal;
        }
    }

    let mut vertical_sums = vec![0u32; width];
    for y in 0..height {
        vertical_sums.fill(0);
        for (k, weight) in kernel.iter().enumerate() {
            let offset = k as isize - radius as isize;
            let yy = y
                .saturating_add_signed(offset)
                .min(height.saturating_sub(1));
            let row = &horizontal_sums[yy * width..(yy + 1) * width];
            for (sum, horizontal) in vertical_sums.iter_mut().zip(row.iter()) {
                *sum = sum.saturating_add(horizontal.saturating_mul(*weight));
            }
        }
        for x in 0..width {
            dst[y * width + x] = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
    }
}

fn gaussian_horizontal_sum_row(
    border: BorderMode,
    rows: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    kernel: &[u32],
    out: &mut [u32],
) -> EidosResult<()> {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let mut horizontal = 0u32;
        for xx in x as i32 - radius..=x as i32 + radius {
            let wx = kernel[(xx - (x as i32 - radius)) as usize];
            let value = sample_luma(border, rows, width, height, xx, y)?;
            horizontal = horizontal.saturating_add((value as u32).saturating_mul(wx));
        }
        *sum = horizontal;
    }
    Ok(())
}

fn gaussian_horizontal_row_for_y<'a>(
    border: BorderMode,
    horizontal_sums: &'a [u32],
    width: usize,
    height: usize,
    y: i32,
) -> EidosResult<&'a [u32]> {
    let mapped_y = if y >= 0 && y < height as i32 {
        y as usize
    } else {
        match border {
            BorderMode::Constant(_) | BorderMode::Transparent => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "constant Gaussian border row must be handled before lookup",
                });
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {
                let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "source frame has no sampleable rows",
                    });
                };
                mapped_y
            }
        }
    };
    let start = mapped_y
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row is outside buffer",
        })
}

fn gaussian_integer_kernel(radius: usize) -> Vec<u32> {
    if radius == 0 {
        return vec![1];
    }
    let order = radius.saturating_mul(2);
    let mut weights = Vec::with_capacity(order.saturating_add(1));
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
    weights
}

pub(super) fn laplacian_buffer_pixel(
    buffer: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> u8 {
    let center = buffer[y * width + x] as i16;
    let up = buffer[y.saturating_sub(1) * width + x] as i16;
    let down = buffer[y.saturating_add(1).min(height.saturating_sub(1)) * width + x] as i16;
    let left = buffer[y * width + x.saturating_sub(1)] as i16;
    let right = buffer[y * width + x.saturating_add(1).min(width.saturating_sub(1))] as i16;
    (4 * center - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8
}

pub(super) fn log_radius1_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    blurred_ring: &mut Vec<u8>,
    horizontal_ring: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    blurred_ring.resize(width.saturating_mul(3), 0);
    horizontal_ring.resize(width.saturating_mul(3), 0);
    ensure_log_horizontal_radius1(src, width, height, 0, horizontal_ring)?;
    ensure_log_horizontal_radius1(src, width, height, 1, horizontal_ring)?;
    fill_log_blurred_radius1(horizontal_ring, blurred_ring, width, height, 0)?;

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let bottom_y = y.saturating_add(1).min(height.saturating_sub(1));
        if let Err(err) =
            ensure_log_horizontal_radius1(src, width, height, bottom_y + 1, horizontal_ring)
                .and_then(|()| {
                    fill_log_blurred_radius1(horizontal_ring, blurred_ring, width, height, bottom_y)
                })
        {
            result = Err(err);
            return;
        }
        let top = match log_ring_row(blurred_ring, width, y.saturating_sub(1)) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let center = match log_ring_row(blurred_ring, width, y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let bottom = match log_ring_row(blurred_ring, width, bottom_y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in 0..width {
            let left = x.saturating_sub(1);
            let right = x.saturating_add(1).min(width.saturating_sub(1));
            let value = 4 * i16::from(center[x])
                - i16::from(top[x])
                - i16::from(bottom[x])
                - i16::from(center[left])
                - i16::from(center[right]);
            dst_row.data()[x] = value.unsigned_abs().min(255) as u8;
        }
    });
    result
}

fn ensure_log_horizontal_radius1(
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: usize,
    horizontal_ring: &mut [u32],
) -> EidosResult<()> {
    let clamped_y = y.min(height.saturating_sub(1));
    fill_log_horizontal_radius1(
        src,
        width,
        clamped_y,
        log_ring_row_mut(horizontal_ring, width, clamped_y)?,
    );
    Ok(())
}

fn fill_log_horizontal_radius1(src: LumaRows<'_>, width: usize, y: usize, out: &mut [u32]) {
    let Ok(row) = src.row(y) else {
        return;
    };
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            fill_log_horizontal_radius1_strided(row.data(), width, 1, out);
        }
        LumaSourceKind::Yuyv => {
            fill_log_horizontal_radius1_strided(row.data(), width, 2, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    fill_log_horizontal_radius1_packed_rgb(row.data(), width, stride, out);
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    fill_log_horizontal_radius1_packed_bgr(row.data(), width, stride, out);
                }
            }
        }
    }
}

fn fill_log_horizontal_radius1_strided(data: &[u8], width: usize, stride: usize, out: &mut [u32]) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1);
        let right = x.saturating_add(1).min(width.saturating_sub(1));
        *sum = u32::from(data[left * stride])
            + 2 * u32::from(data[x * stride])
            + u32::from(data[right * stride]);
    }
}

fn fill_log_horizontal_radius1_packed_rgb(
    data: &[u8],
    width: usize,
    stride: usize,
    out: &mut [u32],
) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1) * stride;
        let center = x * stride;
        let right = x.saturating_add(1).min(width.saturating_sub(1)) * stride;
        *sum = u32::from(rgb_luma(data[left], data[left + 1], data[left + 2]))
            + 2 * u32::from(rgb_luma(data[center], data[center + 1], data[center + 2]))
            + u32::from(rgb_luma(data[right], data[right + 1], data[right + 2]));
    }
}

fn fill_log_horizontal_radius1_packed_bgr(
    data: &[u8],
    width: usize,
    stride: usize,
    out: &mut [u32],
) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1) * stride;
        let center = x * stride;
        let right = x.saturating_add(1).min(width.saturating_sub(1)) * stride;
        *sum = u32::from(rgb_luma(data[left + 2], data[left + 1], data[left]))
            + 2 * u32::from(rgb_luma(data[center + 2], data[center + 1], data[center]))
            + u32::from(rgb_luma(data[right + 2], data[right + 1], data[right]));
    }
}

fn fill_log_blurred_radius1(
    horizontal_ring: &[u32],
    blurred_ring: &mut [u8],
    width: usize,
    height: usize,
    y: usize,
) -> EidosResult<()> {
    let top = log_ring_row(horizontal_ring, width, y.saturating_sub(1))?;
    let center = log_ring_row(horizontal_ring, width, y)?;
    let bottom = log_ring_row(
        horizontal_ring,
        width,
        y.saturating_add(1).min(height.saturating_sub(1)),
    )?;
    let out = log_ring_row_mut(blurred_ring, width, y)?;
    for x in 0..width {
        out[x] = ((top[x] + 2 * center[x] + bottom[x] + 8) / 16).min(255) as u8;
    }
    Ok(())
}

fn log_ring_row<T>(ring: &[T], width: usize, y: usize) -> EidosResult<&[T]> {
    let slot = y % 3;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row end overflowed",
        })?;
    ring.get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row is outside scratch buffer",
        })
}

fn log_ring_row_mut<T>(ring: &mut [T], width: usize, y: usize) -> EidosResult<&mut [T]> {
    let slot = y % 3;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row end overflowed",
        })?;
    ring.get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row is outside scratch buffer",
        })
}

pub(super) fn non_max_suppression_rows(
    magnitude: &crate::EdgeFrame,
    orientation: &crate::LumaFrame,
    dst: &mut crate::EdgeFrame,
    config: NonMaxSuppressionConfig,
) -> EidosResult<()> {
    let mag_rows = magnitude.as_frame().visible_rows(0)?;
    let ori_rows = orientation.as_frame().visible_rows(0)?;
    let width = mag_rows.row_bytes();
    let height = mag_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if width >= 3 && height >= 3 {
        return non_max_suppression_rows_interior(
            mag_rows,
            ori_rows,
            &mut dst_rows,
            width,
            height,
            config.threshold,
        );
    }
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let Some(mag_row) = mag_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS magnitude row is outside edge data",
            });
            return;
        };
        let Some(ori_row) = ori_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS orientation row is outside luma data",
            });
            return;
        };
        for x in 0..width {
            let value = mag_row.data()[x];
            if value < config.threshold {
                row.data()[x] = 0;
                continue;
            }
            let ((x0, y0), (x1, y1)) = nms_neighbors(ori_row.data()[x], x, y, width, height);
            let n0 = mag_rows
                .row(y0)
                .map(|neighbor| neighbor.data()[x0])
                .unwrap_or(0);
            let n1 = mag_rows
                .row(y1)
                .map(|neighbor| neighbor.data()[x1])
                .unwrap_or(0);
            row.data()[x] = if value >= n0 && value >= n1 { value } else { 0 };
        }
    });
    result
}

fn non_max_suppression_rows_interior(
    mag_rows: eidos_core::VisibleRows<'_>,
    ori_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    threshold: u8,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let Some(mag_row) = mag_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS magnitude row is outside edge data",
            });
            return;
        };
        let Some(ori_row) = ori_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS orientation row is outside luma data",
            });
            return;
        };
        let dst = row.data();
        if y == 0 || y + 1 == height {
            for x in 0..width {
                dst[x] = non_max_suppression_pixel(
                    mag_rows,
                    ori_row.data(),
                    width,
                    height,
                    threshold,
                    x,
                    y,
                )
                .unwrap_or_else(|err| {
                    result = Err(err);
                    0
                });
                if result.is_err() {
                    return;
                }
            }
            return;
        }

        let Some(prev_row) = mag_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS previous magnitude row is outside edge data",
            });
            return;
        };
        let Some(next_row) = mag_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NMS next magnitude row is outside edge data",
            });
            return;
        };
        let prev = prev_row.data();
        let curr = mag_row.data();
        let next = next_row.data();
        let ori = ori_row.data();

        dst[0] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, 0, y)
            .unwrap_or_else(|err| {
                result = Err(err);
                0
            });
        if result.is_err() {
            return;
        }
        for x in 1..width - 1 {
            let value = curr[x];
            if value < threshold {
                dst[x] = 0;
                continue;
            }
            let sector = ((ori[x] as u16 + 16) / 32) & 3;
            let (n0, n1) = match sector {
                0 => (curr[x - 1], curr[x + 1]),
                1 => (prev[x + 1], next[x - 1]),
                2 => (prev[x], next[x]),
                _ => (prev[x - 1], next[x + 1]),
            };
            dst[x] = if value >= n0 && value >= n1 { value } else { 0 };
        }
        let x = width - 1;
        dst[x] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, x, y)
            .unwrap_or_else(|err| {
                result = Err(err);
                0
            });
    });
    result
}

fn non_max_suppression_pixel(
    mag_rows: eidos_core::VisibleRows<'_>,
    orientation_row: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let value = mag_rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "NMS magnitude row is outside edge data",
        })?
        .data()[x];
    if value < threshold {
        return Ok(0);
    }
    let ((x0, y0), (x1, y1)) = nms_neighbors(orientation_row[x], x, y, width, height);
    let n0 = mag_rows
        .row(y0)
        .map(|neighbor| neighbor.data()[x0])
        .unwrap_or(0);
    let n1 = mag_rows
        .row(y1)
        .map(|neighbor| neighbor.data()[x1])
        .unwrap_or(0);
    Ok(if value >= n0 && value >= n1 { value } else { 0 })
}

fn nms_neighbors(
    orientation: u8,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> ((usize, usize), (usize, usize)) {
    let sector = ((orientation as u16 + 16) / 32) % 4;
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(width.saturating_sub(1));
    let up = y.saturating_sub(1);
    let down = y.saturating_add(1).min(height.saturating_sub(1));
    match sector {
        0 => ((left, y), (right, y)),
        1 => ((right, up), (left, down)),
        2 => ((x, up), (x, down)),
        _ => ((left, up), (right, down)),
    }
}

pub(super) fn laplacian_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if border == BorderMode::Clamp {
        return laplacian_rows_clamp(src, dst);
    }
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match laplacian_pixel(border, src, width, height, x, y) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(super) fn scharr_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    gradient_rows(border, src, dst, SCHARR_PLAN)
}

pub(super) fn prewitt_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    gradient_rows(border, src, dst, PREWITT_PLAN)
}

pub(super) fn roberts_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match roberts_pixel(border, src, width, height, x, y) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

fn gradient_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    plan: GradientKernelPlan,
) -> EidosResult<()> {
    if border == BorderMode::Clamp {
        return gradient_rows_clamp(src, dst, plan);
    }
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match gradient_pixel(border, src, width, height, x, y, plan) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(super) fn gradient_output_rows(
    config: EdgeConfig,
    src: LumaRows<'_>,
    magnitude: &mut eidos_core::VisibleRowsMut<'_>,
    orientation: Option<&mut eidos_core::VisibleRowsMut<'_>>,
    orientation_values: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let plan = gradient_kernel(config.kernel).ok_or(EidosError::IncompatibleFrames {
        reason: "gradient output requires a directional edge kernel",
    })?;
    if config.border == BorderMode::Clamp {
        return gradient_output_rows_clamp(src, magnitude, orientation, orientation_values, plan);
    }
    let mut result = Ok(());
    let mut orientation_slice = orientation.as_ref().map(|_| {
        orientation_values.resize(width.saturating_mul(height), 0);
        &mut orientation_values[..]
    });
    magnitude.for_each_row_mut(|y, mut magnitude_row| {
        if result.is_err() {
            return;
        }
        for x in 0..width {
            match gradient_components(config.border, src, width, height, x, y, plan) {
                Ok((gx, gy)) => {
                    magnitude_row.data()[x] = gradient_magnitude(gx, gy, plan.divisor);
                    if let Some(values) = orientation_slice.as_mut() {
                        values[y * width + x] = gradient_orientation(gx, gy);
                    }
                }
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result?;
    if let (Some(orientation), Some(values)) = (orientation, orientation_slice) {
        orientation.for_each_row_mut(|y, mut row| {
            let start = y * width;
            let end = start + width;
            row.data()[..width].copy_from_slice(&values[start..end]);
        });
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct GradientKernelPlan {
    x: &'static [i16; 9],
    y: &'static [i16; 9],
    divisor: u16,
}

fn gradient_kernel(kernel: EdgeKernel) -> Option<GradientKernelPlan> {
    match kernel {
        EdgeKernel::Sobel => Some(SOBEL_PLAN),
        EdgeKernel::Scharr => Some(SCHARR_PLAN),
        EdgeKernel::Prewitt => Some(PREWITT_PLAN),
        EdgeKernel::Laplacian | EdgeKernel::Roberts => None,
    }
}

fn sobel_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let (gx, gy) = gradient_components(border, src, width, height, x, y, SOBEL_PLAN)?;
    Ok(gradient_magnitude(gx, gy, 4))
}

const SOBEL_X: [i16; 9] = [-1, 0, 1, -2, 0, 2, -1, 0, 1];
const SOBEL_Y: [i16; 9] = [-1, -2, -1, 0, 0, 0, 1, 2, 1];
const PREWITT_X: [i16; 9] = [-1, 0, 1, -1, 0, 1, -1, 0, 1];
const PREWITT_Y: [i16; 9] = [-1, -1, -1, 0, 0, 0, 1, 1, 1];
const SCHARR_X: [i16; 9] = [-3, 0, 3, -10, 0, 10, -3, 0, 3];
const SCHARR_Y: [i16; 9] = [-3, -10, -3, 0, 0, 0, 3, 10, 3];
const SOBEL_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &SOBEL_X,
    y: &SOBEL_Y,
    divisor: 4,
};
const PREWITT_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &PREWITT_X,
    y: &PREWITT_Y,
    divisor: 3,
};
const SCHARR_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &SCHARR_X,
    y: &SCHARR_Y,
    divisor: 16,
};

fn gradient_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    plan: GradientKernelPlan,
) -> EidosResult<u8> {
    let (gx, gy) = gradient_components(border, src, width, height, x, y, plan)?;
    Ok(gradient_magnitude(gx, gy, plan.divisor))
}

fn gradient_components(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    plan: GradientKernelPlan,
) -> EidosResult<(i16, i16)> {
    let mut gx = 0i16;
    let mut gy = 0i16;
    let mut index = 0usize;
    for yy in y as i32 - 1..=y as i32 + 1 {
        for xx in x as i32 - 1..=x as i32 + 1 {
            let value = sample_luma(border, src, width, height, xx, yy)? as i16;
            gx += plan.x[index] * value;
            gy += plan.y[index] * value;
            index += 1;
        }
    }
    Ok((gx, gy))
}

fn gradient_rows_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    plan: GradientKernelPlan,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return gradient_rows_clamp_strided(src, dst, plan, 1);
        }
        LumaSourceKind::Yuyv => return gradient_rows_clamp_strided(src, dst, plan, 2),
        LumaSourceKind::PackedColor(_) => {}
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = &mut dst_row.data()[..width];
        match gradient_clamp_kind(plan) {
            GradientClampKind::Sobel => {
                for (x, dst) in dst_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = sobel_components_clamp(rows, left, x, right);
                    *dst = gradient_magnitude(gx, gy, SOBEL_PLAN.divisor);
                }
            }
            GradientClampKind::Prewitt => {
                for (x, dst) in dst_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = prewitt_components_clamp(rows, left, x, right);
                    *dst = gradient_magnitude(gx, gy, PREWITT_PLAN.divisor);
                }
            }
            GradientClampKind::Scharr => {
                for (x, dst) in dst_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = scharr_components_clamp(rows, left, x, right);
                    *dst = gradient_magnitude(gx, gy, SCHARR_PLAN.divisor);
                }
            }
            GradientClampKind::Generic => {
                for (x, dst) in dst_data.iter_mut().enumerate() {
                    let (gx, gy) = gradient_components_clamp(rows, x, width, plan);
                    *dst = gradient_magnitude(gx, gy, plan.divisor);
                }
            }
        }
    });
    result
}

fn gradient_rows_clamp_strided(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    plan: GradientKernelPlan,
    stride: usize,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, stride) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "gradient source row is shorter than visible width",
            });
            return;
        }
        let dst_data = &mut dst_row.data()[..width];
        if width == 0 {
            return;
        }
        match gradient_clamp_kind(plan) {
            GradientClampKind::Sobel => {
                dst_data[0] = sobel_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
                for (x, out) in dst_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    *out = sobel_strided(a, b, c, x - 1, x, x + 1, stride);
                }
                if width > 1 {
                    let x = width - 1;
                    dst_data[x] = sobel_strided(a, b, c, x - 1, x, x, stride);
                }
            }
            GradientClampKind::Prewitt => {
                dst_data[0] = prewitt_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
                for (x, out) in dst_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    *out = prewitt_strided(a, b, c, x - 1, x, x + 1, stride);
                }
                if width > 1 {
                    let x = width - 1;
                    dst_data[x] = prewitt_strided(a, b, c, x - 1, x, x, stride);
                }
            }
            GradientClampKind::Scharr => {
                dst_data[0] = scharr_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
                for (x, out) in dst_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    *out = scharr_strided(a, b, c, x - 1, x, x + 1, stride);
                }
                if width > 1 {
                    let x = width - 1;
                    dst_data[x] = scharr_strided(a, b, c, x - 1, x, x, stride);
                }
            }
            GradientClampKind::Generic => {
                for (x, dst) in dst_data.iter_mut().enumerate() {
                    let (gx, gy) = gradient_components_clamp(rows, x, width, plan);
                    *dst = gradient_magnitude(gx, gy, plan.divisor);
                }
            }
        }
    });
    result
}

fn gradient_output_rows_clamp(
    src: LumaRows<'_>,
    magnitude: &mut eidos_core::VisibleRowsMut<'_>,
    orientation: Option<&mut eidos_core::VisibleRowsMut<'_>>,
    orientation_values: &mut Vec<u8>,
    plan: GradientKernelPlan,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if !matches!(gradient_clamp_kind(plan), GradientClampKind::Generic) {
        match src.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                return gradient_output_rows_clamp_strided(
                    src,
                    magnitude,
                    orientation,
                    orientation_values,
                    plan,
                    1,
                );
            }
            LumaSourceKind::Yuyv => {
                return gradient_output_rows_clamp_strided(
                    src,
                    magnitude,
                    orientation,
                    orientation_values,
                    plan,
                    2,
                );
            }
            LumaSourceKind::PackedColor(_) => {}
        }
    }
    let mut result = Ok(());
    let mut orientation_slice = orientation.as_ref().map(|_| {
        orientation_values.resize(width.saturating_mul(height), 0);
        &mut orientation_values[..]
    });
    magnitude.for_each_row_mut(|y, mut magnitude_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let magnitude_data = &mut magnitude_row.data()[..width];
        match gradient_clamp_kind(plan) {
            GradientClampKind::Sobel => {
                for (x, magnitude) in magnitude_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = sobel_components_clamp(rows, left, x, right);
                    *magnitude = gradient_magnitude(gx, gy, SOBEL_PLAN.divisor);
                    if let Some(values) = orientation_slice.as_mut() {
                        values[y * width + x] = gradient_orientation(gx, gy);
                    }
                }
            }
            GradientClampKind::Prewitt => {
                for (x, magnitude) in magnitude_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = prewitt_components_clamp(rows, left, x, right);
                    *magnitude = gradient_magnitude(gx, gy, PREWITT_PLAN.divisor);
                    if let Some(values) = orientation_slice.as_mut() {
                        values[y * width + x] = gradient_orientation(gx, gy);
                    }
                }
            }
            GradientClampKind::Scharr => {
                for (x, magnitude) in magnitude_data.iter_mut().enumerate() {
                    let left = x.saturating_sub(1);
                    let right = x.saturating_add(1).min(width.saturating_sub(1));
                    let (gx, gy) = scharr_components_clamp(rows, left, x, right);
                    *magnitude = gradient_magnitude(gx, gy, SCHARR_PLAN.divisor);
                    if let Some(values) = orientation_slice.as_mut() {
                        values[y * width + x] = gradient_orientation(gx, gy);
                    }
                }
            }
            GradientClampKind::Generic => {
                for (x, magnitude) in magnitude_data.iter_mut().enumerate() {
                    let (gx, gy) = gradient_components_clamp(rows, x, width, plan);
                    *magnitude = gradient_magnitude(gx, gy, plan.divisor);
                    if let Some(values) = orientation_slice.as_mut() {
                        values[y * width + x] = gradient_orientation(gx, gy);
                    }
                }
            }
        }
    });
    result?;
    if let (Some(orientation), Some(values)) = (orientation, orientation_slice) {
        orientation.for_each_row_mut(|y, mut row| {
            let start = y * width;
            let end = start + width;
            row.data()[..width].copy_from_slice(&values[start..end]);
        });
    }
    Ok(())
}

fn gradient_output_rows_clamp_strided(
    src: LumaRows<'_>,
    magnitude: &mut eidos_core::VisibleRowsMut<'_>,
    orientation: Option<&mut eidos_core::VisibleRowsMut<'_>>,
    orientation_values: &mut Vec<u8>,
    plan: GradientKernelPlan,
    stride: usize,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    let mut orientation_slice = orientation.as_ref().map(|_| {
        orientation_values.resize(width.saturating_mul(height), 0);
        &mut orientation_values[..]
    });
    magnitude.for_each_row_mut(|y, mut magnitude_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, stride) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "gradient source row is shorter than visible width",
            });
            return;
        }
        let magnitude_data = &mut magnitude_row.data()[..width];
        if width == 0 {
            return;
        }
        match gradient_clamp_kind(plan) {
            GradientClampKind::Sobel => {
                write_gradient_output_strided_pixel(
                    a,
                    b,
                    c,
                    (0, 0, width.min(2) - 1),
                    stride,
                    SobelLikeKernel::Sobel,
                    &mut magnitude_data[0],
                    orientation_slice.as_deref_mut(),
                    y * width,
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x + 1),
                        stride,
                        SobelLikeKernel::Sobel,
                        magnitude,
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x),
                        stride,
                        SobelLikeKernel::Sobel,
                        &mut magnitude_data[x],
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
            }
            GradientClampKind::Prewitt => {
                write_gradient_output_strided_pixel(
                    a,
                    b,
                    c,
                    (0, 0, width.min(2) - 1),
                    stride,
                    SobelLikeKernel::Prewitt,
                    &mut magnitude_data[0],
                    orientation_slice.as_deref_mut(),
                    y * width,
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x + 1),
                        stride,
                        SobelLikeKernel::Prewitt,
                        magnitude,
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x),
                        stride,
                        SobelLikeKernel::Prewitt,
                        &mut magnitude_data[x],
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
            }
            GradientClampKind::Scharr => {
                write_gradient_output_strided_pixel(
                    a,
                    b,
                    c,
                    (0, 0, width.min(2) - 1),
                    stride,
                    SobelLikeKernel::Scharr,
                    &mut magnitude_data[0],
                    orientation_slice.as_deref_mut(),
                    y * width,
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x + 1),
                        stride,
                        SobelLikeKernel::Scharr,
                        magnitude,
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        a,
                        b,
                        c,
                        (x - 1, x, x),
                        stride,
                        SobelLikeKernel::Scharr,
                        &mut magnitude_data[x],
                        orientation_slice.as_deref_mut(),
                        y * width + x,
                    );
                }
            }
            GradientClampKind::Generic => unreachable!("generic gradient output uses row dispatch"),
        }
    });
    result?;
    if let (Some(orientation), Some(values)) = (orientation, orientation_slice) {
        orientation.for_each_row_mut(|y, mut row| {
            let start = y * width;
            let end = start + width;
            row.data()[..width].copy_from_slice(&values[start..end]);
        });
    }
    Ok(())
}

pub(super) fn gradient_output_rows_clamp_direct(
    config: EdgeConfig,
    src: LumaRows<'_>,
    magnitude: &mut crate::EdgeFrame,
    orientation: &mut crate::LumaFrame,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    let plan = gradient_kernel(config.kernel).ok_or(EidosError::IncompatibleFrames {
        reason: "gradient output requires a directional edge kernel",
    })?;
    let width = src.width();
    let height = src.len();
    let magnitude_shape = magnitude.as_frame().plane_shape(0)?;
    let orientation_shape = orientation.as_frame().plane_shape(0)?;
    if magnitude_shape.height != height
        || orientation_shape.height != height
        || magnitude_shape.row_bytes < width
        || orientation_shape.row_bytes < width
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "gradient output source and destination row shapes differ",
        });
    }

    let mut magnitude_planes = magnitude.as_frame_mut().planes_mut();
    let magnitude_plane =
        magnitude_planes
            .get_mut(0)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "gradient magnitude plane is missing",
            })?;
    let magnitude_stride = magnitude_plane.stride();
    let magnitude_data = magnitude_plane.data();

    let mut orientation_planes = orientation.as_frame_mut().planes_mut();
    let orientation_plane =
        orientation_planes
            .get_mut(0)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "gradient orientation plane is missing",
            })?;
    let orientation_stride = orientation_plane.stride();
    let orientation_data = orientation_plane.data();

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => gradient_output_direct_strided_rows(
            src,
            width,
            height,
            1,
            plan,
            magnitude_data,
            magnitude_stride,
            orientation_data,
            orientation_stride,
        ),
        LumaSourceKind::Yuyv => gradient_output_direct_strided_rows(
            src,
            width,
            height,
            2,
            plan,
            magnitude_data,
            magnitude_stride,
            orientation_data,
            orientation_stride,
        ),
        LumaSourceKind::PackedColor(_) => {
            luma_ring.resize(width.saturating_mul(3), 0);
            let mut tags = [usize::MAX; 3];
            for y in 0..height {
                let y0 = y.saturating_sub(1);
                let y1 = y;
                let y2 = (y + 1).min(height.saturating_sub(1));
                let slot0 = ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags)?;
                let slot1 = ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags)?;
                let slot2 = ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags)?;
                let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
                let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
                let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
                let magnitude_row =
                    visible_output_row_mut(magnitude_data, magnitude_stride, width, y)?;
                let orientation_row =
                    visible_output_row_mut(orientation_data, orientation_stride, width, y)?;
                write_gradient_output_direct_row(
                    a,
                    b,
                    c,
                    width,
                    1,
                    plan,
                    magnitude_row,
                    orientation_row,
                );
            }
            Ok(())
        }
    }
}

fn gradient_output_direct_strided_rows(
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    stride: usize,
    plan: GradientKernelPlan,
    magnitude_data: &mut [u8],
    magnitude_stride: usize,
    orientation_data: &mut [u8],
    orientation_stride: usize,
) -> EidosResult<()> {
    for y in 0..height {
        let rows = clamp_triplet(src, y, height)?;
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, stride) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "gradient source row is shorter than visible width",
            });
        }
        let magnitude_row = visible_output_row_mut(magnitude_data, magnitude_stride, width, y)?;
        let orientation_row =
            visible_output_row_mut(orientation_data, orientation_stride, width, y)?;
        write_gradient_output_direct_row(
            a,
            b,
            c,
            width,
            stride,
            plan,
            magnitude_row,
            orientation_row,
        );
    }
    Ok(())
}

fn visible_output_row_mut(
    data: &mut [u8],
    stride: usize,
    width: usize,
    y: usize,
) -> EidosResult<&mut [u8]> {
    let start = y
        .checked_mul(stride)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row end overflowed",
        })?;
    data.get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row is outside plane data",
        })
}

fn write_gradient_output_direct_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    width: usize,
    stride: usize,
    plan: GradientKernelPlan,
    magnitude: &mut [u8],
    orientation: &mut [u8],
) {
    if width == 0 {
        return;
    }
    let kernel = match gradient_clamp_kind(plan) {
        GradientClampKind::Sobel => SobelLikeKernel::Sobel,
        GradientClampKind::Prewitt => SobelLikeKernel::Prewitt,
        GradientClampKind::Scharr => SobelLikeKernel::Scharr,
        GradientClampKind::Generic => unreachable!("generic gradient output uses row dispatch"),
    };
    write_gradient_output_direct_pixel(
        a,
        b,
        c,
        (0, 0, width.min(2) - 1),
        stride,
        kernel,
        &mut magnitude[0],
        &mut orientation[0],
    );
    for x in 1..width.saturating_sub(1) {
        write_gradient_output_direct_pixel(
            a,
            b,
            c,
            (x - 1, x, x + 1),
            stride,
            kernel,
            &mut magnitude[x],
            &mut orientation[x],
        );
    }
    if width > 1 {
        let x = width - 1;
        write_gradient_output_direct_pixel(
            a,
            b,
            c,
            (x - 1, x, x),
            stride,
            kernel,
            &mut magnitude[x],
            &mut orientation[x],
        );
    }
}

#[inline(always)]
fn write_gradient_output_direct_pixel(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    xs: (usize, usize, usize),
    stride: usize,
    kernel: SobelLikeKernel,
    magnitude: &mut u8,
    orientation: &mut u8,
) {
    let (left, center, right) = xs;
    let (gx, gy, divisor) = match kernel {
        SobelLikeKernel::Sobel => {
            let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SOBEL_PLAN.divisor)
        }
        SobelLikeKernel::Prewitt => {
            let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, PREWITT_PLAN.divisor)
        }
        SobelLikeKernel::Scharr => {
            let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SCHARR_PLAN.divisor)
        }
    };
    *magnitude = gradient_magnitude(gx, gy, divisor);
    *orientation = gradient_orientation(gx, gy);
}

#[derive(Clone, Copy)]
enum GradientClampKind {
    Sobel,
    Prewitt,
    Scharr,
    Generic,
}

fn gradient_clamp_kind(plan: GradientKernelPlan) -> GradientClampKind {
    if plan.x == &SOBEL_X && plan.y == &SOBEL_Y {
        GradientClampKind::Sobel
    } else if plan.x == &PREWITT_X && plan.y == &PREWITT_Y {
        GradientClampKind::Prewitt
    } else if plan.x == &SCHARR_X && plan.y == &SCHARR_Y {
        GradientClampKind::Scharr
    } else {
        GradientClampKind::Generic
    }
}

fn laplacian_rows_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return laplacian_rows_clamp_strided(src, dst, 1);
        }
        LumaSourceKind::Yuyv => return laplacian_rows_clamp_strided(src, dst, 2),
        LumaSourceKind::PackedColor(_) => {}
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = &mut dst_row.data()[..width];
        for (x, dst) in dst_data.iter_mut().enumerate() {
            let left = x.saturating_sub(1);
            let right = x.saturating_add(1).min(width.saturating_sub(1));
            let center = fast_luma(rows[1], x) as i16;
            let up = fast_luma(rows[0], x) as i16;
            let down = fast_luma(rows[2], x) as i16;
            let left = fast_luma(rows[1], left) as i16;
            let right = fast_luma(rows[1], right) as i16;
            *dst = (4 * center - up - down - left - right)
                .unsigned_abs()
                .min(255) as u8;
        }
    });
    result
}

pub(super) fn laplacian_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = &mut dst_row.data()[..width];
        if width == 0 {
            return;
        }
        dst_data[0] = laplacian_luma_slices(a, b, c, 0, 0, width.min(2) - 1);
        for (x, out) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *out = laplacian_luma_slices(a, b, c, x - 1, x, x + 1);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = laplacian_luma_slices(a, b, c, x - 1, x, x);
        }
    });
    result
}

pub(super) fn sobel_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Sobel)
}

pub(super) fn prewitt_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Prewitt)
}

pub(super) fn scharr_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Scharr)
}

fn gradient_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    kernel: SobelLikeKernel,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        write_gradient_magnitude_luma_row(a, b, c, width, kernel, &mut dst_row.data()[..width]);
    });
    result
}

fn write_gradient_magnitude_luma_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    width: usize,
    kernel: SobelLikeKernel,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = gradient_magnitude_luma_slices(a, b, c, 0, 0, width.min(2) - 1, kernel);
    for x in 1..width.saturating_sub(1) {
        dst[x] = gradient_magnitude_luma_slices(a, b, c, x - 1, x, x + 1, kernel);
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = gradient_magnitude_luma_slices(a, b, c, x - 1, x, x, kernel);
    }
}

#[inline(always)]
fn gradient_magnitude_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    kernel: SobelLikeKernel,
) -> u8 {
    match kernel {
        SobelLikeKernel::Sobel => sobel_strided(a, b, c, left, center, right, 1),
        SobelLikeKernel::Prewitt => prewitt_strided(a, b, c, left, center, right, 1),
        SobelLikeKernel::Scharr => scharr_strided(a, b, c, left, center, right, 1),
    }
}

fn laplacian_rows_clamp_strided(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    stride: usize,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, stride) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Laplacian source row is shorter than visible width",
            });
            return;
        }
        let dst_data = &mut dst_row.data()[..width];
        if width == 0 {
            return;
        }
        dst_data[0] = laplacian_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
        for (x, out) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *out = laplacian_strided(a, b, c, x - 1, x, x + 1, stride);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = laplacian_strided(a, b, c, x - 1, x, x, stride);
        }
    });
    result
}

fn gradient_components_clamp(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    plan: GradientKernelPlan,
) -> (i16, i16) {
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(width.saturating_sub(1));
    if plan.x == &SOBEL_X && plan.y == &SOBEL_Y {
        return sobel_components_clamp(rows, left, x, right);
    }
    if plan.x == &PREWITT_X && plan.y == &PREWITT_Y {
        return prewitt_components_clamp(rows, left, x, right);
    }
    if plan.x == &SCHARR_X && plan.y == &SCHARR_Y {
        return scharr_components_clamp(rows, left, x, right);
    }
    let xs = [left, x, right];
    let mut gx = 0i16;
    let mut gy = 0i16;
    let mut index = 0usize;
    for row in rows {
        for xx in xs {
            let value = fast_luma(row, xx) as i16;
            gx += plan.x[index] * value;
            gy += plan.y[index] * value;
            index += 1;
        }
    }
    (gx, gy)
}

fn sobel_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let samples = gradient_samples_clamp(rows, left, center_x, right);
    sobel_components_from_samples(samples)
}

fn prewitt_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = gradient_samples_clamp(rows, left, center_x, right);
    (
        (tr + mr + br) - (tl + ml + bl),
        (bl + bc + br) - (tl + tc + tr),
    )
}

fn scharr_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = gradient_samples_clamp(rows, left, center_x, right);
    (
        (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
        (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
    )
}

fn gradient_samples_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> [i16; 9] {
    match rows[0].kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            gradient_samples_strided(rows, left, center_x, right, 1)
        }
        LumaSourceKind::Yuyv => gradient_samples_strided(rows, left, center_x, right, 2),
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    gradient_samples_packed_rgb(rows, left, center_x, right, stride)
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    gradient_samples_packed_bgr(rows, left, center_x, right, stride)
                }
            }
        }
    }
}

fn gradient_samples_strided(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        i16::from(a[left * stride]),
        i16::from(a[center_x * stride]),
        i16::from(a[right * stride]),
        i16::from(b[left * stride]),
        i16::from(b[center_x * stride]),
        i16::from(b[right * stride]),
        i16::from(c[left * stride]),
        i16::from(c[center_x * stride]),
        i16::from(c[right * stride]),
    ]
}

fn gradient_samples_packed_rgb(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_rgb_luma_i16(a, left * stride),
        packed_rgb_luma_i16(a, center_x * stride),
        packed_rgb_luma_i16(a, right * stride),
        packed_rgb_luma_i16(b, left * stride),
        packed_rgb_luma_i16(b, center_x * stride),
        packed_rgb_luma_i16(b, right * stride),
        packed_rgb_luma_i16(c, left * stride),
        packed_rgb_luma_i16(c, center_x * stride),
        packed_rgb_luma_i16(c, right * stride),
    ]
}

fn gradient_samples_packed_bgr(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_bgr_luma_i16(a, left * stride),
        packed_bgr_luma_i16(a, center_x * stride),
        packed_bgr_luma_i16(a, right * stride),
        packed_bgr_luma_i16(b, left * stride),
        packed_bgr_luma_i16(b, center_x * stride),
        packed_bgr_luma_i16(b, right * stride),
        packed_bgr_luma_i16(c, left * stride),
        packed_bgr_luma_i16(c, center_x * stride),
        packed_bgr_luma_i16(c, right * stride),
    ]
}

fn packed_rgb_luma_i16(data: &[u8], start: usize) -> i16 {
    i16::from(rgb_luma(data[start], data[start + 1], data[start + 2]))
}

fn packed_bgr_luma_i16(data: &[u8], start: usize) -> i16 {
    i16::from(rgb_luma(data[start + 2], data[start + 1], data[start]))
}

fn sobel_components_from_samples(samples: [i16; 9]) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = samples;
    (
        (tr + 2 * mr + br) - (tl + 2 * ml + bl),
        (bl + 2 * bc + br) - (tl + 2 * tc + tr),
    )
}

fn clamp_triplet(src: LumaRows<'_>, y: usize, height: usize) -> EidosResult<[LumaRow<'_>; 3]> {
    let up = y.saturating_sub(1);
    let down = y.saturating_add(1).min(height.saturating_sub(1));
    Ok([src.row(up)?, src.row(y)?, src.row(down)?])
}

fn fast_luma(row: LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => rgb_luma(
                    row.data()[start],
                    row.data()[start + 1],
                    row.data()[start + 2],
                ),
                PackedChannels::Bgr | PackedChannels::Bgra => rgb_luma(
                    row.data()[start + 2],
                    row.data()[start + 1],
                    row.data()[start],
                ),
            }
        }
    }
}

fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * r as u16 + 150u16 * g as u16 + 29u16 * b as u16) >> 8) as u8
}

fn ensure_packed_luma_ring_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    tags: &mut [usize; 3],
) -> EidosResult<usize> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    let LumaSourceKind::PackedColor(channels) = row.kind() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed luma ring requires packed color rows",
        });
    };
    let bpp = channels.bytes_per_pixel();
    if row.data().len() < width.saturating_mul(bpp) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color row is shorter than visible width",
        });
    }
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                *dst = rgb_luma(pixel[0], pixel[1], pixel[2]);
            }
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                *dst = rgb_luma(pixel[2], pixel[1], pixel[0]);
            }
        }
    }
    tags[slot] = y;
    Ok(slot)
}

#[inline(always)]
fn laplacian_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
) -> u8 {
    (4 * i16::from(b[center])
        - i16::from(a[center])
        - i16::from(c[center])
        - i16::from(b[left])
        - i16::from(b[right]))
    .unsigned_abs()
    .min(255) as u8
}

fn rows_have_strided_width(rows: [&[u8]; 3], width: usize, stride: usize) -> bool {
    let required = width.saturating_sub(1).saturating_mul(stride) + usize::from(width > 0);
    rows.into_iter().all(|row| row.len() >= required)
}

#[inline(always)]
fn sample_strided(row: &[u8], x: usize, stride: usize) -> i16 {
    i16::from(row[x * stride])
}

#[inline(always)]
fn sobel_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, SOBEL_PLAN.divisor)
}

#[inline(always)]
fn sobel_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (tr + 2 * mr + br) - (tl + 2 * ml + bl);
    let gy = (bl + 2 * bc + br) - (tl + 2 * tc + tr);
    (gx, gy)
}

#[inline(always)]
fn prewitt_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, PREWITT_PLAN.divisor)
}

#[inline(always)]
fn prewitt_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (tr + mr + br) - (tl + ml + bl);
    let gy = (bl + bc + br) - (tl + tc + tr);
    (gx, gy)
}

#[inline(always)]
fn scharr_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, SCHARR_PLAN.divisor)
}

#[inline(always)]
fn scharr_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl);
    let gy = (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr);
    (gx, gy)
}

#[derive(Clone, Copy)]
enum SobelLikeKernel {
    Sobel,
    Prewitt,
    Scharr,
}

#[inline(always)]
fn write_gradient_output_strided_pixel(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    xs: (usize, usize, usize),
    stride: usize,
    kernel: SobelLikeKernel,
    magnitude: &mut u8,
    orientation_values: Option<&mut [u8]>,
    offset: usize,
) {
    let (left, center, right) = xs;
    let (gx, gy, divisor) = match kernel {
        SobelLikeKernel::Sobel => {
            let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SOBEL_PLAN.divisor)
        }
        SobelLikeKernel::Prewitt => {
            let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, PREWITT_PLAN.divisor)
        }
        SobelLikeKernel::Scharr => {
            let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SCHARR_PLAN.divisor)
        }
    };
    *magnitude = gradient_magnitude(gx, gy, divisor);
    if let Some(values) = orientation_values {
        values[offset] = gradient_orientation(gx, gy);
    }
}

#[inline(always)]
fn laplacian_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let center_value = sample_strided(b, center, stride);
    let up = sample_strided(a, center, stride);
    let down = sample_strided(c, center, stride);
    let left = sample_strided(b, left, stride);
    let right = sample_strided(b, right, stride);
    (4 * center_value - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8
}

fn gradient_magnitude(gx: i16, gy: i16, divisor: u16) -> u8 {
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

fn gradient_orientation(gx: i16, gy: i16) -> u8 {
    if gy == 0 {
        return if gx == 0 {
            0
        } else if gx > 0 {
            128
        } else {
            255
        };
    }
    if gx == 0 {
        return if gy > 0 { 191 } else { 64 };
    }
    const LUT_RADIUS: i16 = 1020;
    if gx.unsigned_abs() <= LUT_RADIUS as u16 && gy.unsigned_abs() <= LUT_RADIUS as u16 {
        let width = usize::from(LUT_RADIUS as u16) * 2 + 1;
        let gx_index = (gx + LUT_RADIUS) as usize;
        let gy_index = (gy + LUT_RADIUS) as usize;
        return gradient_orientation_lut()[gy_index * width + gx_index];
    }
    gradient_orientation_atan2(gx, gy)
}

fn gradient_orientation_lut() -> &'static [u8] {
    const LUT_RADIUS: i16 = 1020;
    static LUT: OnceLock<Box<[u8]>> = OnceLock::new();
    LUT.get_or_init(|| {
        let width = usize::from(LUT_RADIUS as u16) * 2 + 1;
        let mut values = vec![0u8; width * width].into_boxed_slice();
        let scale = 255.0 / (std::f32::consts::PI * 2.0);
        // atan2 is quadrant-symmetric; build one quadrant and mirror it to
        // avoid millions of equivalent transcendental calls on first use.
        for ay in 1..=LUT_RADIUS {
            for ax in 1..=LUT_RADIUS {
                let theta = (ay as f32).atan2(ax as f32);
                let positive_positive = ((theta + std::f32::consts::PI) * scale).round() as u8;
                let positive_negative = ((std::f32::consts::PI - theta) * scale).round() as u8;
                let negative_positive =
                    ((std::f32::consts::PI * 2.0 - theta) * scale).round() as u8;
                let negative_negative = (theta * scale).round() as u8;
                let px = (ax + LUT_RADIUS) as usize;
                let nx = (LUT_RADIUS - ax) as usize;
                let py = (ay + LUT_RADIUS) as usize;
                let ny = (LUT_RADIUS - ay) as usize;
                values[py * width + px] = positive_positive;
                values[ny * width + px] = positive_negative;
                values[py * width + nx] = negative_positive;
                values[ny * width + nx] = negative_negative;
            }
        }
        for value in -LUT_RADIUS..=LUT_RADIUS {
            let index = (value + LUT_RADIUS) as usize;
            values[LUT_RADIUS as usize * width + index] = gradient_orientation_atan2(value, 0);
            values[index * width + LUT_RADIUS as usize] = gradient_orientation_atan2(0, value);
        }
        values
    })
}

fn gradient_orientation_atan2(gx: i16, gy: i16) -> u8 {
    if gx == 0 && gy == 0 {
        return 0;
    }
    let angle = (gy as f32).atan2(gx as f32);
    ((angle + std::f32::consts::PI) * (255.0 / (std::f32::consts::PI * 2.0))).round() as u8
}

fn laplacian_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let up = sample_luma(border, src, width, height, x as i32, y as i32 - 1)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let left = sample_luma(border, src, width, height, x as i32 - 1, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    Ok((4 * center - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8)
}

fn roberts_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let diagonal = sample_luma(border, src, width, height, x as i32 + 1, y as i32 + 1)? as i16;
    let gx = center - diagonal;
    let gy = right - down;
    Ok((gx.unsigned_abs() + gy.unsigned_abs()).min(255) as u8)
}
