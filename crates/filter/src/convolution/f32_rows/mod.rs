pub(crate) use super::*;
pub(crate) fn convolve_f32_rows_clamp(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if config.width == 3 && config.height == 3 && config.anchor_x == 1 && config.anchor_y == 1 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_native(
                    config, src, dst, width, height,
                );
            }
            return convolve_f32_rows_3x3_clamp_native(config, src, dst, width, height);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_luma_ring(
                    config, src, dst, width, height, luma_ring, luma_tags,
                );
            }
            return convolve_f32_rows_3x3_clamp_luma_ring(
                config, src, dst, width, height, luma_ring, luma_tags,
            );
        }
        if is_f32_cross_sharpen(config) {
            return convolve_f32_cross_sharpen_rows_3x3_clamp(config, src, dst, width, height);
        }
        return convolve_f32_rows_3x3_clamp(config, src, dst, width, height);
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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

pub(crate) fn convolve_f32_rows_3x3_clamp_luma_ring(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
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
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_f32_3x3_luma_slices_edge(a, b, c, 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_luma_slices_interior(a, b, c, x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_luma_slices_edge(a, b, c, x, width, config);
        }
    });
    result
}

pub(crate) fn convolve_f32_cross_sharpen_rows_3x3_clamp(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    config: &F32KernelConfig,
    src: LumaRows<'_>,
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
        dst_data[0] = convolve_f32_3x3_pixel_clamp_edge([row0, row1, row2], 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_pixel_interior([row0, row1, row2], x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_pixel_clamp_edge([row0, row1, row2], x, width, config);
        }
    });
    result
}

pub(crate) fn convolve_f32_rows_3x3_clamp_native(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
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
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_f32_3x3_luma_slices_edge(a, b, c, 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_luma_slices_interior(a, b, c, x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_luma_slices_edge(a, b, c, x, width, config);
        }
    });
    result
}
