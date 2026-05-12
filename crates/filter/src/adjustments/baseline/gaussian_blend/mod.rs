pub(crate) use super::*;
pub(crate) fn gaussian_blur_into_scratch(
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

pub(crate) fn blend_gaussian_3x3_clamp_in_place(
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

#[inline(always)]
pub(crate) fn blend_gaussian_3x3_pixel(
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

pub(crate) fn ensure_native_horizontal_3tap_plane_row_u16(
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

pub(crate) fn horizontal_ring_row_u16(horizontal_sums: &[u16], width: usize, y: usize) -> &[u16] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row_u16(data: &[u8], width: usize, out: &mut [u16]) {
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

pub(crate) fn gaussian_blur_3x3_separable_clamp(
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

pub(crate) fn ensure_horizontal_3tap_row(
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

pub(crate) fn horizontal_ring_row(horizontal_sums: &[u32], width: usize, y: usize) -> &[u32] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u32]) {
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

pub(crate) fn horizontal_3tap_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u32],
) {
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

pub(crate) fn horizontal_3tap_packed_row(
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
