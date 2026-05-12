use super::*;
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
