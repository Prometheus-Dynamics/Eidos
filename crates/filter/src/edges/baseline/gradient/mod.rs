pub(crate) use super::*;
pub(crate) fn laplacian_rows(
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

pub(crate) fn scharr_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    gradient_rows(border, src, dst, SCHARR_PLAN)
}

pub(crate) fn prewitt_rows(
    border: BorderMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    gradient_rows(border, src, dst, PREWITT_PLAN)
}

pub(crate) fn roberts_rows(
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

pub(crate) fn gradient_rows(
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

pub(crate) fn gradient_output_rows(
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
pub(crate) struct GradientKernelPlan {
    pub(crate) x: &'static [i16; 9],
    pub(crate) y: &'static [i16; 9],
    pub(crate) divisor: u16,
}

pub(crate) fn gradient_kernel(kernel: EdgeKernel) -> Option<GradientKernelPlan> {
    match kernel {
        EdgeKernel::Sobel => Some(SOBEL_PLAN),
        EdgeKernel::Scharr => Some(SCHARR_PLAN),
        EdgeKernel::Prewitt => Some(PREWITT_PLAN),
        EdgeKernel::Laplacian | EdgeKernel::Roberts => None,
    }
}

pub(crate) fn sobel_pixel(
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

pub(crate) const SOBEL_X: [i16; 9] = [-1, 0, 1, -2, 0, 2, -1, 0, 1];
pub(crate) const SOBEL_Y: [i16; 9] = [-1, -2, -1, 0, 0, 0, 1, 2, 1];
pub(crate) const PREWITT_X: [i16; 9] = [-1, 0, 1, -1, 0, 1, -1, 0, 1];
pub(crate) const PREWITT_Y: [i16; 9] = [-1, -1, -1, 0, 0, 0, 1, 1, 1];
pub(crate) const SCHARR_X: [i16; 9] = [-3, 0, 3, -10, 0, 10, -3, 0, 3];
pub(crate) const SCHARR_Y: [i16; 9] = [-3, -10, -3, 0, 0, 0, 3, 10, 3];
pub(crate) const SOBEL_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &SOBEL_X,
    y: &SOBEL_Y,
    divisor: 4,
};
pub(crate) const PREWITT_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &PREWITT_X,
    y: &PREWITT_Y,
    divisor: 3,
};
pub(crate) const SCHARR_PLAN: GradientKernelPlan = GradientKernelPlan {
    x: &SCHARR_X,
    y: &SCHARR_Y,
    divisor: 16,
};

pub(crate) fn gradient_pixel(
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

pub(crate) fn gradient_components(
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

pub(crate) fn gradient_rows_clamp(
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

pub(crate) fn gradient_rows_clamp_strided(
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

pub(crate) fn gradient_output_rows_clamp(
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

pub(crate) fn gradient_output_rows_clamp_strided(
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

pub(crate) fn gradient_output_rows_clamp_direct(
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

pub(crate) fn gradient_output_direct_strided_rows(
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

pub(crate) fn visible_output_row_mut(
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

pub(crate) fn write_gradient_output_direct_row(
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
pub(crate) fn write_gradient_output_direct_pixel(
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
pub(crate) enum GradientClampKind {
    Sobel,
    Prewitt,
    Scharr,
    Generic,
}

pub(crate) fn gradient_clamp_kind(plan: GradientKernelPlan) -> GradientClampKind {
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
