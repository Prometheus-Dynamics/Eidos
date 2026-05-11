use crate::EidosResult;
use eidos_core::EidosError;
use eidos_frame::{luma_source, packed_luma, LumaPolicy, LumaRows, LumaSourceKind};
use eidos_sampling::sample_luma;

pub(super) fn min_max_luma(frame: &crate::LumaFrame) -> EidosResult<(u8, u8)> {
    let width = frame.as_frame().plane_shape(0)?.width;
    let rows = frame.as_frame().visible_rows(0)?;
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "min/max source row is outside frame data",
        })?;
        for value in row.data().iter().take(width) {
            min_value = min_value.min(*value);
            max_value = max_value.max(*value);
        }
    }
    Ok((min_value, max_value))
}

pub(super) fn gaussian_blur_into_scratch(
    frame: &crate::LumaFrame,
    radius: u32,
    border: crate::BorderMode,
    blurred: &mut Vec<u8>,
    kernel: &mut Vec<u32>,
) -> EidosResult<usize> {
    let source = luma_source(frame.as_frame(), LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let width = rows.width();
    let height = rows.len();
    blurred.resize(width.saturating_mul(height), 0);
    *kernel = gaussian_integer_kernel(radius as usize);
    if border == crate::BorderMode::Clamp && radius == 1 {
        kernel.resize(width.saturating_mul(3), 0);
        return gaussian_blur_3x3_separable_clamp(rows, blurred, kernel).map(|()| width);
    }
    let radius = radius as i32;
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            for yy in y as i32 - radius..=y as i32 + radius {
                let wy = kernel[(yy - (y as i32 - radius)) as usize];
                for xx in x as i32 - radius..=x as i32 + radius {
                    let wx = kernel[(xx - (x as i32 - radius)) as usize];
                    let value = sample_luma(border, rows, width, height, xx, yy)?;
                    sum = sum.saturating_add((value as u32).saturating_mul(wx).saturating_mul(wy));
                }
            }
            blurred[y * width + x] = ((sum + area / 2) / area).min(255) as u8;
        }
    }
    Ok(width)
}

pub(super) fn blend_gaussian_3x3_clamp_in_place(
    frame: &mut crate::LumaFrame,
    horizontal_sums: &mut Vec<u16>,
    blend_table: &[u8],
) -> EidosResult<usize> {
    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    horizontal_sums.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut planes = frame.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane is missing",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    if native_rows_are_equal(data, stride, width, height)? {
        blend_gaussian_3x3_equal_rows_in_place(
            data,
            stride,
            width,
            height,
            horizontal_sums,
            blend_table,
        )?;
        return Ok(width);
    }
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            ensure_native_horizontal_3tap_plane_row_u16(
                data,
                stride,
                width,
                yy,
                horizontal_sums,
                &mut tags,
            )?;
        }
        let row0 = horizontal_ring_row_u16(horizontal_sums, width, y0);
        let row1 = horizontal_ring_row_u16(horizontal_sums, width, y1);
        let row2 = horizontal_ring_row_u16(horizontal_sums, width, y2);
        let start = y
            .checked_mul(stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row offset overflowed",
            })?;
        let end = start
            .checked_add(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row end offset overflowed",
            })?;
        let row = data
            .get_mut(start..end)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row is outside plane data",
            })?;
        let mut x = 0usize;
        while x + 4 <= width {
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 1);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 2);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 3);
            x += 4;
        }
        while x < width {
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
            x += 1;
        }
    }
    Ok(width)
}

fn native_rows_are_equal(
    data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    if height <= 1 || width == 0 {
        return Ok(true);
    }
    let first = data
        .get(0..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row is outside plane data",
        })?;
    for y in 1..height {
        let start = y
            .checked_mul(stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian source row offset overflowed",
            })?;
        let end = start
            .checked_add(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian source row end overflowed",
            })?;
        let row = data
            .get(start..end)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian source row is outside plane data",
            })?;
        if row != first {
            return Ok(false);
        }
    }
    Ok(true)
}

fn blend_gaussian_3x3_equal_rows_in_place(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    horizontal_sums: &mut Vec<u16>,
    blend_table: &[u8],
) -> EidosResult<()> {
    horizontal_sums.resize(width, 0);
    let row = data
        .get(0..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row is outside plane data",
        })?;
    horizontal_3tap_native_row_u16(row, width, horizontal_sums);
    {
        let first = data
            .get_mut(0..width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Gaussian source row is outside plane data",
            })?;
        let mut x = 0usize;
        while x + 4 <= width {
            blend_gaussian_equal_row_pixel(first, horizontal_sums, blend_table, x);
            blend_gaussian_equal_row_pixel(first, horizontal_sums, blend_table, x + 1);
            blend_gaussian_equal_row_pixel(first, horizontal_sums, blend_table, x + 2);
            blend_gaussian_equal_row_pixel(first, horizontal_sums, blend_table, x + 3);
            x += 4;
        }
        while x < width {
            blend_gaussian_equal_row_pixel(first, horizontal_sums, blend_table, x);
            x += 1;
        }
    }
    if height > 1 {
        for y in 1..height {
            let start = y
                .checked_mul(stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian destination row offset overflowed",
                })?;
            let end = start
                .checked_add(width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian destination row end overflowed",
                })?;
            if end > data.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "Gaussian destination row is outside plane data",
                });
            }
            data.copy_within(0..width, start);
        }
    }
    Ok(())
}

#[inline(always)]
fn blend_gaussian_equal_row_pixel(
    row: &mut [u8],
    horizontal_sums: &[u16],
    blend_table: &[u8],
    x: usize,
) {
    let original = row[x] as usize;
    let blurred = ((u32::from(horizontal_sums[x]) + 2) / 4) as usize;
    row[x] = blend_table[(original << 8) | blurred];
}

#[inline(always)]
fn blend_gaussian_3x3_pixel(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    blend_table: &[u8],
    x: usize,
) {
    let original = row[x] as usize;
    let blurred =
        ((u32::from(row0[x]) + 2 * u32::from(row1[x]) + u32::from(row2[x]) + 8) / 16) as usize;
    row[x] = blend_table[(original << 8) | blurred];
}

fn ensure_native_horizontal_3tap_plane_row_u16(
    data: &mut [u8],
    stride: usize,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let start = y
        .checked_mul(stride)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row end overflowed",
        })?;
    let row = data
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row is outside frame data",
        })?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    horizontal_3tap_native_row_u16(row, width, out);
    tags[slot] = y;
    Ok(())
}

fn horizontal_ring_row_u16(horizontal_sums: &[u16], width: usize, y: usize) -> &[u16] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

fn horizontal_3tap_native_row_u16(data: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[width.min(2) - 1]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
    }
    if width > 1 {
        out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
    }
}

fn gaussian_blur_3x3_separable_clamp(
    rows: LumaRows<'_>,
    blurred: &mut [u8],
    horizontal_sums: &mut [u32],
) -> EidosResult<()> {
    let width = rows.width();
    let height = rows.len();
    let mut tags = [usize::MAX; 3];
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            ensure_horizontal_3tap_row(rows, width, yy, horizontal_sums, &mut tags)?;
        }
        let row0 = horizontal_ring_row(horizontal_sums, width, y0);
        let row1 = horizontal_ring_row(horizontal_sums, width, y1);
        let row2 = horizontal_ring_row(horizontal_sums, width, y2);
        let out = &mut blurred[y * width..(y + 1) * width];
        for (x, dst) in out.iter_mut().enumerate() {
            *dst = ((row0[x] + 2 * row1[x] + row2[x] + 8) / 16) as u8;
        }
    }
    Ok(())
}

fn ensure_horizontal_3tap_row(
    rows: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u32],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = rows.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_3tap_native_row(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            horizontal_3tap_strided_row::<2>(row.data(), width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            horizontal_3tap_packed_row(row.data(), width, channels, out);
        }
    }
    tags[slot] = y;
    Ok(())
}

fn horizontal_ring_row(horizontal_sums: &[u32], width: usize, y: usize) -> &[u32] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u32]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[width.min(2) - 1]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
    }
    if width > 1 {
        out[width - 1] = u32::from(data[width - 2]) + 3 * u32::from(data[width - 1]);
    }
}

fn horizontal_3tap_strided_row<const STRIDE: usize>(data: &[u8], width: usize, out: &mut [u32]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u32::from(data[(x - 1) * STRIDE])
            + 2 * u32::from(data[x * STRIDE])
            + u32::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u32::from(data[(width - 2) * STRIDE]) + 3 * u32::from(data[(width - 1) * STRIDE]);
    }
}

fn horizontal_3tap_packed_row(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u32],
) {
    if width == 0 {
        return;
    }
    let bpp = channels.bytes_per_pixel();
    out[0] = 3 * u32::from(packed_luma(&data[..bpp], channels))
        + u32::from(packed_luma(
            &data[(width.min(2) - 1) * bpp..width.min(2) * bpp],
            channels,
        ));
    for x in 1..width.saturating_sub(1) {
        let prev = (x - 1) * bpp;
        let center = x * bpp;
        let next = (x + 1) * bpp;
        out[x] = u32::from(packed_luma(&data[prev..prev + bpp], channels))
            + 2 * u32::from(packed_luma(&data[center..center + bpp], channels))
            + u32::from(packed_luma(&data[next..next + bpp], channels));
    }
    if width > 1 {
        let prev = (width - 2) * bpp;
        let center = (width - 1) * bpp;
        out[width - 1] = u32::from(packed_luma(&data[prev..prev + bpp], channels))
            + 3 * u32::from(packed_luma(&data[center..center + bpp], channels));
    }
}

pub(super) fn stretch_luma(frame: &mut crate::LumaFrame, low: u8, high: u8) -> EidosResult<()> {
    let width = frame.as_frame().plane_shape(0)?.width;
    let low = low as i32;
    let range = (high as i32 - low).max(1);
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for value in row.data().iter_mut().take(width) {
            let scaled = ((*value as i32 - low) * 255 + range / 2) / range;
            *value = scaled.clamp(0, 255) as u8;
        }
    });
    Ok(())
}

pub(super) fn build_equalize_table(histogram: &[u32; 256], table: &mut [u8; 256]) {
    let total: u32 = histogram.iter().sum();
    if total == 0 {
        table.fill(0);
        return;
    }
    let cdf_min = histogram
        .iter()
        .copied()
        .find(|count| *count != 0)
        .unwrap_or(0);
    if cdf_min == total {
        for (i, value) in table.iter_mut().enumerate() {
            *value = i as u8;
        }
        return;
    }
    let mut cdf = 0u32;
    for (i, count) in histogram.iter().enumerate() {
        cdf += *count;
        let value = ((cdf.saturating_sub(cdf_min)) as f32 / (total - cdf_min) as f32) * 255.0;
        table[i] = value.round().clamp(0.0, 255.0) as u8;
    }
}

pub(super) fn gaussian_integer_kernel(radius: usize) -> Vec<u32> {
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
