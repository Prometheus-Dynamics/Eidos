use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn gradient_output_rows_clamp(
    src: &LumaRows<'_>,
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
            LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {}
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
    src: &LumaRows<'_>,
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
                    GradientStridedPixel {
                        rows: [a, b, c],
                        xs: (0, 0, width.min(2) - 1),
                        stride,
                        kernel: SobelLikeKernel::Sobel,
                        orientation_values: orientation_slice.as_deref_mut(),
                        offset: y * width,
                    },
                    &mut magnitude_data[0],
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x + 1),
                            stride,
                            kernel: SobelLikeKernel::Sobel,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        magnitude,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x),
                            stride,
                            kernel: SobelLikeKernel::Sobel,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        &mut magnitude_data[x],
                    );
                }
            }
            GradientClampKind::Prewitt => {
                write_gradient_output_strided_pixel(
                    GradientStridedPixel {
                        rows: [a, b, c],
                        xs: (0, 0, width.min(2) - 1),
                        stride,
                        kernel: SobelLikeKernel::Prewitt,
                        orientation_values: orientation_slice.as_deref_mut(),
                        offset: y * width,
                    },
                    &mut magnitude_data[0],
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x + 1),
                            stride,
                            kernel: SobelLikeKernel::Prewitt,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        magnitude,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x),
                            stride,
                            kernel: SobelLikeKernel::Prewitt,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        &mut magnitude_data[x],
                    );
                }
            }
            GradientClampKind::Scharr => {
                write_gradient_output_strided_pixel(
                    GradientStridedPixel {
                        rows: [a, b, c],
                        xs: (0, 0, width.min(2) - 1),
                        stride,
                        kernel: SobelLikeKernel::Scharr,
                        orientation_values: orientation_slice.as_deref_mut(),
                        offset: y * width,
                    },
                    &mut magnitude_data[0],
                );
                for (x, magnitude) in magnitude_data
                    .iter_mut()
                    .enumerate()
                    .take(width.saturating_sub(1))
                    .skip(1)
                {
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x + 1),
                            stride,
                            kernel: SobelLikeKernel::Scharr,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        magnitude,
                    );
                }
                if width > 1 {
                    let x = width - 1;
                    write_gradient_output_strided_pixel(
                        GradientStridedPixel {
                            rows: [a, b, c],
                            xs: (x - 1, x, x),
                            stride,
                            kernel: SobelLikeKernel::Scharr,
                            orientation_values: orientation_slice.as_deref_mut(),
                            offset: y * width + x,
                        },
                        &mut magnitude_data[x],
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
