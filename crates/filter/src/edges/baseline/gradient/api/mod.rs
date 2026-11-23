use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn edge_luma_row(
    config: EdgeConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    if dst.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "edge destination row is shorter than visible width",
        });
    }
    if config.border == BorderMode::Clamp {
        if config.kernel == EdgeKernel::Roberts {
            return match src.kind() {
                LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                    roberts_clamp_strided_row::<1>(src, y, dst)
                }
                LumaSourceKind::Yuyv => roberts_clamp_strided_row::<2>(src, y, dst),
                LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
                    edge_luma_scalar_row(config, src, y, dst)
                }
            };
        }
        let stride = match src.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => Some(1),
            LumaSourceKind::Yuyv => Some(2),
            LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => None,
        };
        if let Some(stride) = stride {
            return match config.kernel {
                EdgeKernel::Sobel => gradient_clamp_strided_row(src, y, SOBEL_PLAN, stride, dst),
                EdgeKernel::Prewitt => {
                    gradient_clamp_strided_row(src, y, PREWITT_PLAN, stride, dst)
                }
                EdgeKernel::Scharr => gradient_clamp_strided_row(src, y, SCHARR_PLAN, stride, dst),
                EdgeKernel::Laplacian => laplacian_clamp_strided_row(src, y, stride, dst),
                EdgeKernel::Roberts => unreachable!("Roberts clamp dispatches before 3x3 edges"),
            };
        }
    }
    edge_luma_scalar_row(config, src, y, dst)
}

fn edge_luma_scalar_row(
    config: EdgeConfig,
    src: &LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    for (x, dst) in dst.iter_mut().enumerate().take(width) {
        *dst = match config.kernel {
            EdgeKernel::Sobel => sobel_pixel(config.border, src, width, height, x, y)?,
            EdgeKernel::Prewitt => {
                gradient_pixel(config.border, src, width, height, x, y, PREWITT_PLAN)?
            }
            EdgeKernel::Scharr => {
                gradient_pixel(config.border, src, width, height, x, y, SCHARR_PLAN)?
            }
            EdgeKernel::Laplacian => laplacian_pixel(config.border, src, width, height, x, y)?,
            EdgeKernel::Roberts => roberts_pixel(config.border, src, width, height, x, y)?,
        };
    }
    Ok(())
}

pub(crate) fn gradient_output_rows(
    config: EdgeConfig,
    src: &LumaRows<'_>,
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
    src: &LumaRows<'_>,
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
    src: &LumaRows<'_>,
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
    src: &LumaRows<'_>,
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
