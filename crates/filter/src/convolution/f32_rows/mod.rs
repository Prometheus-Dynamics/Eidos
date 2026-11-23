pub(crate) use super::*;
use crate::lanes::NativeTaps;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Writes one output row for an owned f32 plan without shared mutable scratch.
pub(crate) fn convolve_f32_row(
    evaluator: F32KernelEvaluator<'_>,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let config = evaluator.config();
    let width = src.width();
    let height = src.len();
    if config.border != crate::BorderMode::Clamp {
        for (x, output) in dst.iter_mut().enumerate().take(width) {
            let mut sum = 0.0f32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - config.anchor_x as i32,
                        y as i32 + ky as i32 - config.anchor_y as i32,
                    )?;
                    sum += f32::from(sample) * config.kernel[ky * config.width + kx];
                }
            }
            *output = sum
                .mul_add(config.scale, config.offset)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
        return Ok(());
    }

    if config.width == 3 && config.height == 3 && config.anchor_x == 1 && config.anchor_y == 1 {
        let rows = clamp_three_rows(src, y, height)?;
        if is_f32_cross_sharpen(config) {
            if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
                write_cross_sharpen_luma_row(
                    rows[0].data(),
                    rows[1].data(),
                    rows[2].data(),
                    &mut dst[..width],
                    config.offset as i32,
                );
            } else {
                write_f32_cross_sharpen_row(rows, dst, width, config.offset as i32);
            }
            return Ok(());
        }

        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            write_f32_3x3_native_row(rows, dst, width, evaluator);
        } else {
            write_f32_3x3_row(rows, dst, width, evaluator);
        }
        return Ok(());
    }

    let clamped_y = |ky: usize| {
        if ky <= config.anchor_y {
            y.saturating_sub(config.anchor_y - ky)
        } else {
            y.saturating_add(ky - config.anchor_y)
                .min(height.saturating_sub(1))
        }
    };
    let mut interior = 0..0;
    if evaluator.vector() && matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        let mut rows: [&[u8]; super::f32_vector::MAX_VECTOR_ROWS] =
            [&[]; super::f32_vector::MAX_VECTOR_ROWS];
        let mut sources = [None; super::f32_vector::MAX_VECTOR_ROWS];
        for (ky, source) in sources.iter_mut().enumerate().take(config.height) {
            *source = Some(src.row(clamped_y(ky))?);
        }
        for (row, source) in rows.iter_mut().zip(&sources).take(config.height) {
            *row = source
                .as_ref()
                .and_then(|source| source.data().get(..width))
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "luma source row is shorter than visible width",
                })?;
        }
        interior = super::f32_vector::convolve_f32_interior(
            config,
            &rows[..config.height],
            &mut dst[..width],
        );
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width - interior.len());
    }
    for (x, output) in dst.iter_mut().enumerate().take(width) {
        if interior.contains(&x) {
            continue;
        }
        let mut sum = 0.0f32;
        for ky in 0..config.height {
            let row = src.row(clamped_y(ky))?;
            for kx in 0..config.width {
                let xx = clamp_kernel_x(x, kx, config.anchor_x, width);
                sum += f32::from(fast_luma(row, xx)) * config.kernel[ky * config.width + kx];
            }
        }
        *output = sum
            .mul_add(config.scale, config.offset)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    Ok(())
}

fn write_f32_cross_sharpen_row(rows: [LumaRow<'_>; 3], dst: &mut [u8], width: usize, offset: i32) {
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

fn write_f32_3x3_row(
    rows: [LumaRow<'_>; 3],
    dst: &mut [u8],
    width: usize,
    evaluator: F32KernelEvaluator<'_>,
) {
    if let Some(offset) = evaluator.emboss_offset() {
        write_integral_f32_emboss_row(rows, &mut dst[..width], offset);
        return;
    }
    if width == 0 {
        return;
    }
    dst[0] = convolve_f32_3x3_pixel_clamp_edge(rows, 0, width, evaluator);
    if rows[0].kind() == LumaSourceKind::Yuyv && evaluator.vector() {
        let raw = rows.map(|row| row.data());
        let interior = super::f32_vector::convolve_f32_interior_yuyv(
            evaluator.config(),
            &raw,
            &mut dst[..width],
        );
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width - interior.len());
    } else {
        for (x, output) in dst
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *output = convolve_f32_3x3_pixel_interior(rows, x, evaluator);
        }
    }
    if width > 1 {
        dst[width - 1] = convolve_f32_3x3_pixel_clamp_edge(rows, width - 1, width, evaluator);
    }
}

fn write_f32_3x3_native_row(
    rows: [LumaRow<'_>; 3],
    dst: &mut [u8],
    width: usize,
    evaluator: F32KernelEvaluator<'_>,
) {
    let [a, b, c] = rows.map(|row| row.data());
    write_f32_3x3_luma_slices_row(a, b, c, &mut dst[..width], evaluator);
}

fn write_f32_3x3_luma_slices_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    dst: &mut [u8],
    evaluator: F32KernelEvaluator<'_>,
) {
    if let Some(offset) = evaluator.emboss_offset() {
        write_integral_f32_emboss_luma_row(a, b, c, dst, offset);
        return;
    }
    let width = dst.len();
    if width == 0 {
        return;
    }
    dst[0] = convolve_f32_3x3_luma_slices_edge(a, b, c, 0, width, evaluator);
    if evaluator.vector() {
        let interior =
            super::f32_vector::convolve_f32_interior(evaluator.config(), &[a, b, c], dst);
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width - interior.len());
        if width > 1 {
            dst[width - 1] =
                convolve_f32_3x3_luma_slices_edge(a, b, c, width - 1, width, evaluator);
        }
        return;
    }
    for (x, output) in dst
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        *output = convolve_f32_3x3_luma_slices_interior(a, b, c, x, evaluator);
    }
    if width > 1 {
        dst[width - 1] = convolve_f32_3x3_luma_slices_edge(a, b, c, width - 1, width, evaluator);
    }
}

pub(crate) fn convolve_f32_rows_clamp(
    evaluator: F32KernelEvaluator<'_>,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let config = evaluator.config();
    if config.width == 3 && config.height == 3 && config.anchor_x == 1 && config.anchor_y == 1 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_native(
                    config, src, dst, width, height,
                );
            }
            return convolve_f32_rows_3x3_clamp_native(evaluator, src, dst, width, height);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        ) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_luma_ring(
                    config, src, dst, width, height, luma_ring, luma_tags,
                );
            }
            return convolve_f32_rows_3x3_clamp_luma_ring(
                evaluator, src, dst, width, height, luma_ring, luma_tags,
            );
        }
        if is_f32_cross_sharpen(config) {
            return convolve_f32_cross_sharpen_rows_3x3_clamp(config, src, dst, width, height);
        }
        return convolve_f32_rows_3x3_clamp(evaluator, src, dst, width, height);
    }
    let mut result = Ok(());
    let mut rows = Vec::with_capacity(config.height);
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if let Err(err) =
            clamp_window_rows_into(src, y, height, config.height, config.anchor_y, &mut rows)
        {
            result = Err(err);
            return;
        }
        for (x, dst) in dst_row.data()[..width].iter_mut().enumerate() {
            let mut sum = 0.0f32;
            for (ky, row) in rows.iter().copied().enumerate().take(config.height) {
                for kx in 0..config.width {
                    let xx = clamp_kernel_x(x, kx, config.anchor_x, width);
                    sum += fast_luma(row, xx) as f32 * config.kernel[ky * config.width + kx];
                }
            }
            *dst = (sum.mul_add(config.scale, config.offset).round()).clamp(0.0, 255.0) as u8;
        }
    });
    result
}

pub(crate) fn convolve_cross_sharpen_rows_3x3_clamp_luma_ring(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    convolve_cross_sharpen_luma_ring(src, dst, width, height, config.offset, luma_ring, luma_tags)
}

pub(crate) fn convolve_f32_cross_sharpen_rows_3x3_clamp_luma_ring(
    config: &F32KernelConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    convolve_cross_sharpen_luma_ring(
        src,
        dst,
        width,
        height,
        config.offset as i32,
        luma_ring,
        luma_tags,
    )
}

pub(crate) fn convolve_cross_sharpen_luma_ring(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    offset: i32,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        write_cross_sharpen_luma_row(a, b, c, &mut dst_data[..width], offset);
    });
    result
}

pub(crate) fn convolve_rows_3x3_clamp_luma_ring(
    config: ConvolutionConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] =
            convolve_3x3_luma_slices_edge(a, b, c, 0, width, config.kernel, divisor, config.offset);
        if conv3x3_vector_route(config.kernel, divisor) {
            conv3x3_interior::<NativeTaps>(
                config.kernel,
                divisor,
                config.offset,
                [a, b, c],
                &mut dst_data[..width],
            );
        } else {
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

pub(crate) fn convolve_f32_rows_3x3_clamp_luma_ring(
    evaluator: F32KernelEvaluator<'_>,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        write_f32_3x3_luma_slices_row(a, b, c, &mut dst_data[..width], evaluator);
    });
    result
}

pub(crate) fn convolve_f32_cross_sharpen_rows_3x3_clamp(
    config: &F32KernelConfig,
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
        dst_data[0] =
            cross_sharpen_pixel_clamp_edge([row0, row1, row2], 0, width, config.offset as i32);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_pixel_interior([row0, row1, row2], x, config.offset as i32);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] =
                cross_sharpen_pixel_clamp_edge([row0, row1, row2], x, width, config.offset as i32);
        }
    });
    result
}

pub(crate) fn convolve_f32_cross_sharpen_rows_3x3_clamp_native(
    config: &F32KernelConfig,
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
        let offset = config.offset as i32;
        write_cross_sharpen_luma_row(a, b, c, &mut dst_data[..width], offset);
    });
    result
}

pub(crate) fn convolve_f32_rows_3x3_clamp(
    evaluator: F32KernelEvaluator<'_>,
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
        write_f32_3x3_row([row0, row1, row2], dst_data, width, evaluator);
    });
    result
}

pub(crate) fn convolve_f32_rows_3x3_clamp_native(
    evaluator: F32KernelEvaluator<'_>,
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
        write_f32_3x3_luma_slices_row(a, b, c, &mut dst_data[..width], evaluator);
    });
    result
}
