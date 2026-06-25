use super::*;

pub(crate) fn perspective_nearest_fixed_point_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    if bpp == 0 || bpp > 4 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dy = dy as i64;
        let mut x_num = fixed.m01.saturating_mul(dy).saturating_add(fixed.m02);
        let mut y_num = fixed.m11.saturating_mul(dy).saturating_add(fixed.m12);
        let mut w_den = fixed.m21.saturating_mul(dy).saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width.saturating_mul(bpp)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point perspective warp destination row is shorter than visible width",
            });
            return;
        };
        for dx in 0..dst_width {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            let sample = match sample_nearest(
                src_rows,
                src_width,
                src_height,
                bpp,
                BorderMode::Clamp,
                point,
            ) {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let dst_start = dx * bpp;
            dst_data[dst_start..dst_start + bpp].copy_from_slice(&sample[..bpp]);
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}

pub(crate) fn perspective_nearest_fixed_point_clamp_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    if bpp == 0 || bpp > 4 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let window = validate_dst_window(window, dst_width, dst_height)?;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let x_start = i64::from(window.x);
    let x_end = window.right() as usize;
    let y_start = window.y as usize;
    let y_end = window.bottom() as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() || dy < y_start || dy >= y_end {
            return;
        }
        let dy = dy as i64;
        let mut x_num = fixed
            .m00
            .saturating_mul(x_start)
            .saturating_add(fixed.m01.saturating_mul(dy))
            .saturating_add(fixed.m02);
        let mut y_num = fixed
            .m10
            .saturating_mul(x_start)
            .saturating_add(fixed.m11.saturating_mul(dy))
            .saturating_add(fixed.m12);
        let mut w_den = fixed
            .m20
            .saturating_mul(x_start)
            .saturating_add(fixed.m21.saturating_mul(dy))
            .saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width.saturating_mul(bpp)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point perspective window warp destination row is shorter than visible width",
            });
            return;
        };
        for dx in window.x as usize..x_end {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            let sample = match sample_nearest(
                src_rows,
                src_width,
                src_height,
                bpp,
                BorderMode::Clamp,
                point,
            ) {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let dst_start = dx * bpp;
            dst_data[dst_start..dst_start + bpp].copy_from_slice(&sample[..bpp]);
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}

pub(crate) fn perspective_linear_fixed_point_clamp_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    if first_plane_bytes_per_pixel(format_class)? != 1 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dy = dy as i64;
        let mut x_num = fixed.m01.saturating_mul(dy).saturating_add(fixed.m02);
        let mut y_num = fixed.m11.saturating_mul(dy).saturating_add(fixed.m12);
        let mut w_den = fixed.m21.saturating_mul(dy).saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point linear perspective destination row is shorter than visible width",
            });
            return;
        };
        for dst in dst_data.iter_mut() {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            *dst = match sample_linear_luma_clamp(src_rows, src_width, src_height, point) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}

pub(crate) fn perspective_linear_fixed_point_clamp_luma_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    if first_plane_bytes_per_pixel(format_class)? != 1 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let window = validate_dst_window(window, dst_width, dst_height)?;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let x_start = i64::from(window.x);
    let x_end = window.right() as usize;
    let y_start = window.y as usize;
    let y_end = window.bottom() as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() || dy < y_start || dy >= y_end {
            return;
        }
        let dy_fixed = dy as i64;
        let mut x_num = fixed
            .m00
            .saturating_mul(x_start)
            .saturating_add(fixed.m01.saturating_mul(dy_fixed))
            .saturating_add(fixed.m02);
        let mut y_num = fixed
            .m10
            .saturating_mul(x_start)
            .saturating_add(fixed.m11.saturating_mul(dy_fixed))
            .saturating_add(fixed.m12);
        let mut w_den = fixed
            .m20
            .saturating_mul(x_start)
            .saturating_add(fixed.m21.saturating_mul(dy_fixed))
            .saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point linear perspective window destination row is shorter than visible width",
            });
            return;
        };
        for dst in dst_data[window.x as usize..x_end].iter_mut() {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            *dst = match sample_linear_luma_clamp(src_rows, src_width, src_height, point) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}

pub(crate) fn perspective_linear_fixed_point_clamp_packed_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    if bpp <= 1 || bpp > 4 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dy = dy as i64;
        let mut x_num = fixed.m01.saturating_mul(dy).saturating_add(fixed.m02);
        let mut y_num = fixed.m11.saturating_mul(dy).saturating_add(fixed.m12);
        let mut w_den = fixed.m21.saturating_mul(dy).saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width.saturating_mul(bpp)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point linear perspective packed destination row is shorter than visible width",
            });
            return;
        };
        for pixel in dst_data.chunks_exact_mut(bpp) {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            let sample = match sample_linear(src_rows, src_width, src_height, bpp, BorderMode::Clamp, point) {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            pixel.copy_from_slice(&sample[..bpp]);
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}

pub(crate) fn perspective_linear_fixed_point_clamp_packed_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
) -> EidosResult<bool> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(false);
    };
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    if bpp <= 1 || bpp > 4 {
        return Ok(false);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let window = validate_dst_window(window, dst_width, dst_height)?;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let x_start = i64::from(window.x);
    let x_end = window.right() as usize;
    let y_start = window.y as usize;
    let y_end = window.bottom() as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() || dy < y_start || dy >= y_end {
            return;
        }
        let dy_fixed = dy as i64;
        let mut x_num = fixed
            .m00
            .saturating_mul(x_start)
            .saturating_add(fixed.m01.saturating_mul(dy_fixed))
            .saturating_add(fixed.m02);
        let mut y_num = fixed
            .m10
            .saturating_mul(x_start)
            .saturating_add(fixed.m11.saturating_mul(dy_fixed))
            .saturating_add(fixed.m12);
        let mut w_den = fixed
            .m20
            .saturating_mul(x_start)
            .saturating_add(fixed.m21.saturating_mul(dy_fixed))
            .saturating_add(fixed.m22);
        let Some(dst_data) = dst_row.data().get_mut(..dst_width.saturating_mul(bpp)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point linear perspective packed window destination row is shorter than visible width",
            });
            return;
        };
        let start = window.x as usize * bpp;
        let end = x_end * bpp;
        for pixel in dst_data[start..end].chunks_exact_mut(bpp) {
            let point = fixed_perspective_point(x_num, y_num, w_den);
            let sample = match sample_linear(src_rows, src_width, src_height, bpp, BorderMode::Clamp, point) {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            pixel.copy_from_slice(&sample[..bpp]);
            x_num = x_num.saturating_add(fixed.m00);
            y_num = y_num.saturating_add(fixed.m10);
            w_den = w_den.saturating_add(fixed.m20);
        }
    });
    result.map(|_| true)
}
