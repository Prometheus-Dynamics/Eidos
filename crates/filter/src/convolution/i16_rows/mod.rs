pub(crate) use super::*;
use crate::lanes::{NativeTaps, YuyvTaps};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Writes one independent output row without borrowing shared mutable scratch.
///
/// This is the row kernel used by the safe serial/Rayon dispatcher. Packed
/// color 3x3 clamp kernels and YUYV cross-sharpen deliberately stay on the
/// retained luma-ring route, so that route never races over shared scratch.
pub(crate) fn convolve_i16_row(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| i32::from(*value)).sum()
    } else {
        config.divisor
    };

    if config.border != crate::BorderMode::Clamp {
        let radius_x = (config.width / 2) as i32;
        let radius_y = (config.height / 2) as i32;
        for (x, output) in dst.iter_mut().enumerate().take(width) {
            let mut sum = 0i32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - radius_x,
                        y as i32 + ky as i32 - radius_y,
                    )?;
                    sum += i32::from(sample) * i32::from(config.kernel[ky * config.width + kx]);
                }
            }
            *output = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
        }
        return Ok(());
    }

    if config.width == 3 && config.height == 3 {
        let rows = clamp_three_rows(src, y, height)?;
        if is_i16_cross_sharpen(config) {
            if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
                write_cross_sharpen_luma_row(
                    rows[0].data(),
                    rows[1].data(),
                    rows[2].data(),
                    &mut dst[..width],
                    config.offset,
                );
            } else {
                write_cross_sharpen_row(rows, dst, width, config.offset);
            }
            return Ok(());
        }

        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            write_i16_3x3_native_row(rows, dst, width, config, divisor);
        } else {
            write_i16_3x3_row(rows, dst, width, config, divisor);
        }
        return Ok(());
    }

    let radius_x = config.width / 2;
    let radius_y = config.height / 2;
    for (x, output) in dst.iter_mut().enumerate().take(width) {
        let mut sum = 0i32;
        for ky in 0..config.height {
            let yy = if ky <= radius_y {
                y.saturating_sub(radius_y - ky)
            } else {
                y.saturating_add(ky - radius_y)
                    .min(height.saturating_sub(1))
            };
            let row = src.row(yy)?;
            for kx in 0..config.width {
                let xx = clamp_kernel_x(x, kx, radius_x, width);
                sum += i32::from(fast_luma(row, xx))
                    * i32::from(config.kernel[ky * config.width + kx]);
            }
        }
        *output = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
    }
    Ok(())
}

fn write_cross_sharpen_row(rows: [LumaRow<'_>; 3], dst: &mut [u8], width: usize, offset: i32) {
    if width == 0 {
        return;
    }
    dst[0] = cross_sharpen_pixel_clamp_edge(rows, 0, width, offset);
    for (x, output) in dst
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        *output = cross_sharpen_pixel_interior(rows, x, offset);
    }
    if width > 1 {
        dst[width - 1] = cross_sharpen_pixel_clamp_edge(rows, width - 1, width, offset);
    }
}

fn write_i16_3x3_row(
    rows: [LumaRow<'_>; 3],
    dst: &mut [u8],
    width: usize,
    config: ConvolutionConfig,
    divisor: i32,
) {
    if width == 0 {
        return;
    }
    dst[0] = convolve_3x3_pixel_clamp_edge(rows, 0, width, config.kernel, divisor, config.offset);
    if rows[0].kind() == LumaSourceKind::Yuyv && conv3x3_vector_route(config.kernel, divisor) {
        let raw = rows.map(|row| row.data());
        conv3x3_interior::<YuyvTaps>(
            config.kernel,
            divisor,
            config.offset,
            raw,
            &mut dst[..width],
        );
    } else {
        for (x, output) in dst
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *output = convolve_3x3_pixel_interior(rows, x, config.kernel, divisor, config.offset);
        }
    }
    if width > 1 {
        dst[width - 1] = convolve_3x3_pixel_clamp_edge(
            rows,
            width - 1,
            width,
            config.kernel,
            divisor,
            config.offset,
        );
    }
}

fn write_i16_3x3_native_row(
    rows: [LumaRow<'_>; 3],
    dst: &mut [u8],
    width: usize,
    config: ConvolutionConfig,
    divisor: i32,
) {
    if width == 0 {
        return;
    }
    let [a, b, c] = rows.map(|row| row.data());
    dst[0] =
        convolve_3x3_luma_slices_edge(a, b, c, 0, width, config.kernel, divisor, config.offset);
    if conv3x3_vector_route(config.kernel, divisor) {
        conv3x3_interior::<NativeTaps>(
            config.kernel,
            divisor,
            config.offset,
            [a, b, c],
            &mut dst[..width],
        );
    } else {
        for (x, output) in dst
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *output = convolve_3x3_luma_slices_interior(
                a,
                b,
                c,
                x,
                config.kernel,
                divisor,
                config.offset,
            );
        }
    }
    if width > 1 {
        dst[width - 1] = convolve_3x3_luma_slices_edge(
            a,
            b,
            c,
            width - 1,
            width,
            config.kernel,
            divisor,
            config.offset,
        );
    }
}

pub(crate) fn convolve_rows(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_rows_clamp(config, src, dst, width, height, luma_ring, luma_tags);
    }
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| *value as i32).sum()
    } else {
        config.divisor
    };
    let radius_x = (config.width / 2) as i32;
    let radius_y = (config.height / 2) as i32;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut sum = 0i32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = match sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - radius_x,
                        y as i32 + ky as i32 - radius_y,
                    ) {
                        Ok(value) => value as i32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    sum += sample * config.kernel[ky * config.width + kx] as i32;
                }
            }
            *dst = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
        }
    });
    result
}

pub(crate) fn convolve_f32_rows(
    evaluator: F32KernelEvaluator<'_>,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let config = evaluator.config();
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_f32_rows_clamp(evaluator, src, dst, width, height, luma_ring, luma_tags);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut sum = 0.0f32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = match sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - config.anchor_x as i32,
                        y as i32 + ky as i32 - config.anchor_y as i32,
                    ) {
                        Ok(value) => value as f32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    sum += sample * config.kernel[ky * config.width + kx];
                }
            }
            *dst = (sum.mul_add(config.scale, config.offset).round()).clamp(0.0, 255.0) as u8;
        }
    });
    result
}

pub(crate) fn convolve_rows_clamp(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| *value as i32).sum()
    } else {
        config.divisor
    };
    let radius_x = config.width / 2;
    let radius_y = config.height / 2;
    if config.width == 3 && config.height == 3 && radius_x == 1 && radius_y == 1 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            if is_i16_cross_sharpen(config) {
                return convolve_cross_sharpen_rows_3x3_clamp_native(
                    config, src, dst, width, height,
                );
            }
            return convolve_rows_3x3_clamp_native(config, src, dst, width, height, divisor);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ) {
            if is_i16_cross_sharpen(config) {
                return convolve_cross_sharpen_rows_3x3_clamp_luma_ring(
                    config, src, dst, width, height, luma_ring, luma_tags,
                );
            }
            return convolve_rows_3x3_clamp_luma_ring(
                config, src, dst, width, height, divisor, luma_ring, luma_tags,
            );
        }
        if is_i16_cross_sharpen(config) {
            return convolve_cross_sharpen_rows_3x3_clamp(config, src, dst, width, height);
        }
        return convolve_rows_3x3_clamp(config, src, dst, width, height, divisor);
    }
    let mut result = Ok(());
    let mut rows = Vec::with_capacity(config.height);
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if let Err(err) = clamp_window_rows_into(src, y, height, config.height, radius_y, &mut rows)
        {
            result = Err(err);
            return;
        }
        for (x, dst) in dst_row.data()[..width].iter_mut().enumerate() {
            let mut sum = 0i32;
            for (ky, row) in rows.iter().copied().enumerate().take(config.height) {
                for kx in 0..config.width {
                    let xx = clamp_kernel_x(x, kx, radius_x, width);
                    sum += fast_luma(row, xx) as i32 * config.kernel[ky * config.width + kx] as i32;
                }
            }
            *dst = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
        }
    });
    result
}

pub(crate) fn convolve_cross_sharpen_rows_3x3_clamp(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = cross_sharpen_pixel_clamp_edge([row0, row1, row2], 0, width, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_pixel_interior([row0, row1, row2], x, config.offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] =
                cross_sharpen_pixel_clamp_edge([row0, row1, row2], x, width, config.offset);
        }
    });
    result
}

pub(crate) fn convolve_cross_sharpen_rows_3x3_clamp_native(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        write_cross_sharpen_luma_row(a, b, c, &mut dst_data[..width], config.offset);
    });
    result
}

pub(crate) fn convolve_rows_3x3_clamp(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let kernel = config.kernel;
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_3x3_pixel_clamp_edge(
            [row0, row1, row2],
            0,
            width,
            kernel,
            divisor,
            config.offset,
        );
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst =
                convolve_3x3_pixel_interior([row0, row1, row2], x, kernel, divisor, config.offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_3x3_pixel_clamp_edge(
                [row0, row1, row2],
                x,
                width,
                kernel,
                divisor,
                config.offset,
            );
        }
    });
    result
}

pub(crate) fn convolve_rows_3x3_clamp_native(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] =
            convolve_3x3_luma_slices_edge(a, b, c, 0, width, config.kernel, divisor, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_3x3_luma_slices_interior(
                a,
                b,
                c,
                x,
                config.kernel,
                divisor,
                config.offset,
            );
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_3x3_luma_slices_edge(
                a,
                b,
                c,
                x,
                width,
                config.kernel,
                divisor,
                config.offset,
            );
        }
    });
    result
}
