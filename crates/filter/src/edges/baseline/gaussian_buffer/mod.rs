pub(crate) use super::*;
pub(crate) use eidos_sampling::border_coord;
#[cfg(feature = "rayon")]
use rayon::prelude::*;
pub(crate) use std::sync::OnceLock;

pub(crate) fn gaussian_to_buffer(
    radius: u32,
    border: BorderMode,
    rows: LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u32>,
    vertical_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    let kernel = gaussian_integer_kernel(radius as usize);
    let radius = radius as i32;
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    if width == 0 || height == 0 {
        vertical_sums.clear();
        return Ok(());
    }
    #[cfg(feature = "rayon")]
    if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        horizontal_sums
            .par_chunks_mut(width)
            .enumerate()
            .try_for_each(|(y, out)| {
                gaussian_horizontal_sum_row(
                    border, rows, width, height, y as i32, radius, &kernel, out,
                )
            })?;
        let horizontal_sums = horizontal_sums.as_slice();
        dst.par_chunks_mut(width)
            .take(height)
            .enumerate()
            .try_for_each(|(y, out)| {
                gaussian_vertical_output_row(
                    border,
                    horizontal_sums,
                    width,
                    height,
                    y,
                    radius,
                    &kernel,
                    kernel_sum,
                    area,
                    out,
                )
            })?;
        vertical_sums.resize(width, 0);
        return Ok(());
    }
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
    vertical_sums.resize(width, 0);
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

pub(crate) fn gaussian_to_buffer_luma_clamp(
    radius: u32,
    src: &[u8],
    width: usize,
    height: usize,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u32>,
    vertical_sums: &mut Vec<u32>,
) {
    let kernel = gaussian_integer_kernel(radius as usize);
    let radius = radius as usize;
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    if width == 0 || height == 0 {
        vertical_sums.clear();
        return;
    }

    #[cfg(feature = "rayon")]
    if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        horizontal_sums
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(y, out)| {
                let src_row = &src[y * width..(y + 1) * width];
                for (x, sum) in out.iter_mut().enumerate() {
                    let mut horizontal = 0u32;
                    for (k, weight) in kernel.iter().enumerate() {
                        let offset = k as isize - radius as isize;
                        let xx = x.saturating_add_signed(offset).min(width.saturating_sub(1));
                        horizontal = horizontal
                            .saturating_add(u32::from(src_row[xx]).saturating_mul(*weight));
                    }
                    *sum = horizontal;
                }
            });
        let horizontal_sums = horizontal_sums.as_slice();
        dst.par_chunks_mut(width)
            .take(height)
            .enumerate()
            .for_each(|(y, out)| {
                for (x, value) in out.iter_mut().enumerate() {
                    let mut sum = 0u32;
                    for (k, weight) in kernel.iter().enumerate() {
                        let offset = k as isize - radius as isize;
                        let yy = y
                            .saturating_add_signed(offset)
                            .min(height.saturating_sub(1));
                        sum = sum.saturating_add(
                            horizontal_sums[yy * width + x].saturating_mul(*weight),
                        );
                    }
                    *value = ((sum + area / 2) / area).min(255) as u8;
                }
            });
        vertical_sums.resize(width, 0);
        return;
    }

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

    vertical_sums.resize(width, 0);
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

/// Full-scratch separable radius-1 Clamp Gaussian used by large composite
/// pipelines. Horizontal rows retain the existing native architecture kernel;
/// derived YUYV rows use the same luma samples and rounding as the scalar
/// oracle. The caller uses the shared output executor for the subsequent
/// composite phase and therefore owns the reported scheduling decision.
#[cfg(feature = "rayon")]
pub(crate) fn gaussian_radius1_clamp_to_buffer_parallel(
    rows: LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u32>,
    vertical_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    if width == 0 || height == 0 {
        horizontal_sums.clear();
        vertical_sums.clear();
        return Ok(());
    }
    if matches!(rows.kind(), LumaSourceKind::PackedColor(_)) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "parallel radius-1 Gaussian received packed-color luma rows",
        });
    }
    horizontal_sums.resize(width.saturating_mul(height), 0);
    horizontal_sums
        .par_chunks_mut(width)
        .enumerate()
        .try_for_each(|(y, out)| {
            let row = rows.row(y)?;
            match row.kind() {
                LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                    eidos_frame::horizontal_3tap_luma_row_u32(row.data(), width, out);
                }
                LumaSourceKind::Yuyv => {
                    horizontal_3tap_strided_luma_row_u32(row.data(), width, 2, out);
                }
                LumaSourceKind::PackedColor(_) => unreachable!("packed luma was rejected"),
            }
            Ok::<(), EidosError>(())
        })?;
    let horizontal_sums = horizontal_sums.as_slice();
    dst.par_chunks_mut(width)
        .take(height)
        .enumerate()
        .for_each(|(y, out)| {
            let y0 = y.saturating_sub(1);
            let y2 = (y + 1).min(height - 1);
            let row0 = &horizontal_sums[y0 * width..(y0 + 1) * width];
            let row1 = &horizontal_sums[y * width..(y + 1) * width];
            let row2 = &horizontal_sums[y2 * width..(y2 + 1) * width];
            for (x, value) in out.iter_mut().enumerate() {
                *value = ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u8;
            }
        });
    vertical_sums.resize(width, 0);
    Ok(())
}

#[cfg(feature = "rayon")]
fn horizontal_3tap_strided_luma_row_u32(data: &[u8], width: usize, stride: usize, out: &mut [u32]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[(width.min(2) - 1) * stride]);
    for (x, value) in out
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        *value = u32::from(data[(x - 1) * stride])
            + 2 * u32::from(data[x * stride])
            + u32::from(data[(x + 1) * stride]);
    }
    if width > 1 {
        out[width - 1] =
            u32::from(data[(width - 2) * stride]) + 3 * u32::from(data[(width - 1) * stride]);
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "rayon")]
fn gaussian_vertical_output_row(
    border: BorderMode,
    horizontal_sums: &[u32],
    width: usize,
    height: usize,
    y: usize,
    radius: i32,
    kernel: &[u32],
    kernel_sum: u32,
    area: u32,
    out: &mut [u8],
) -> EidosResult<()> {
    for (x, value) in out.iter_mut().enumerate().take(width) {
        let mut sum = 0u32;
        for yy in y as i32 - radius..=y as i32 + radius {
            let wy = kernel[(yy - (y as i32 - radius)) as usize];
            if yy < 0 || yy >= height as i32 {
                match border {
                    BorderMode::Constant(value) => {
                        sum = sum.saturating_add(
                            u32::from(value)
                                .saturating_mul(kernel_sum)
                                .saturating_mul(wy),
                        );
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
            sum = sum.saturating_add(row[x].saturating_mul(wy));
        }
        *value = ((sum + area / 2) / area).min(255) as u8;
    }
    Ok(())
}

pub(crate) fn gaussian_horizontal_sum_row(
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

pub(crate) fn gaussian_horizontal_row_for_y(
    border: BorderMode,
    horizontal_sums: &[u32],
    width: usize,
    height: usize,
    y: i32,
) -> EidosResult<&[u32]> {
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

pub(crate) fn gaussian_integer_kernel(radius: usize) -> Vec<u32> {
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
