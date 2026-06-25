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
    prepare_gaussian_integer_kernel(radius as usize, kernel);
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

pub(crate) fn blend_gaussian_3x3_clamp_linear_in_place(
    frame: &mut crate::LumaFrame,
    horizontal_sums: &mut Vec<u16>,
    mode: GaussianBlendLinearMode,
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
        blend_gaussian_3x3_linear_row(row, row0, row1, row2, mode);
    }
    Ok(width)
}

#[derive(Clone, Copy)]
pub(crate) enum GaussianBlendLinearMode {
    UnsharpAmount050,
    UnsharpAmount075,
    UnsharpAmount100,
    HighBoost15,
    HighBoost20,
}

impl GaussianBlendLinearMode {
    pub(crate) fn unsharp_amount(amount: f32) -> Option<Self> {
        if amount == 0.5 {
            Some(Self::UnsharpAmount050)
        } else if amount == 0.75 {
            Some(Self::UnsharpAmount075)
        } else if amount == 1.0 {
            Some(Self::UnsharpAmount100)
        } else {
            None
        }
    }

    pub(crate) fn high_boost(boost: f32) -> Option<Self> {
        if boost == 1.5 {
            Some(Self::HighBoost15)
        } else if boost == 2.0 {
            Some(Self::HighBoost20)
        } else {
            None
        }
    }
}

pub(crate) fn blend_gaussian_3x3_linear_row(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) {
    let len = row.len().min(row0.len()).min(row1.len()).min(row2.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if super::neon::blend_gaussian_3x3_linear_row(
            &mut row[..len],
            &row0[..len],
            &row1[..len],
            &row2[..len],
            mode,
        ) {
            return;
        }
    }
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    {
        if super::x86::blend_gaussian_3x3_linear_row(
            &mut row[..len],
            &row0[..len],
            &row1[..len],
            &row2[..len],
            mode,
        ) {
            return;
        }
    }
    for x in 0..len {
        let original = u16::from(row[x]);
        let blurred = (row0[x] + 2 * row1[x] + row2[x] + 8) >> 4;
        row[x] = blend_gaussian_linear_value(original, blurred, mode);
    }
}

#[inline(always)]
pub(crate) fn blend_gaussian_linear_value(
    original: u16,
    blurred: u16,
    mode: GaussianBlendLinearMode,
) -> u8 {
    let value = match mode {
        GaussianBlendLinearMode::UnsharpAmount050 => {
            // original + (original - blurred) * 0.5, rounded then clamped.
            let n = 3 * i32::from(original) - i32::from(blurred);
            if n <= 0 { 0 } else { ((n + 1) >> 1).min(255) }
        }
        GaussianBlendLinearMode::UnsharpAmount075 => {
            // original + (original - blurred) * 0.75, rounded then clamped.
            let n = 7 * i32::from(original) - 3 * i32::from(blurred);
            if n <= 0 { 0 } else { ((n + 2) >> 2).min(255) }
        }
        GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
            // original + (original - blurred), equivalent to high-boost 2.0.
            let n = 2 * i32::from(original) - i32::from(blurred);
            n.clamp(0, 255)
        }
        GaussianBlendLinearMode::HighBoost15 => {
            // original * 1.5 - blurred * 0.5, rounded then clamped.
            let n = 3 * i32::from(original) - i32::from(blurred);
            if n <= 0 { 0 } else { ((n + 1) >> 1).min(255) }
        }
    };
    value as u8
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
    eidos_frame::horizontal_3tap_luma_row_u16(data, width, out);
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
    eidos_frame::horizontal_3tap_luma_row_u32(data, width, out);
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
    for (x, out_cell) in out
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        let prev = (x - 1) * bpp;
        let center = x * bpp;
        let next = (x + 1) * bpp;
        *out_cell = u32::from(packed_luma(&data[prev..prev + bpp], channels))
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
