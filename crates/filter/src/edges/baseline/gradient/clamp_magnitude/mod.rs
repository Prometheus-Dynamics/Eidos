use super::*;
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
        if stride == 1 {
            let mode = match gradient_clamp_kind(plan) {
                GradientClampKind::Sobel => Some(Gradient3x3MagnitudeMode::Sobel),
                GradientClampKind::Prewitt => Some(Gradient3x3MagnitudeMode::Prewitt),
                GradientClampKind::Scharr => Some(Gradient3x3MagnitudeMode::Scharr),
                GradientClampKind::Generic => None,
            };
            if let Some(mode) = mode {
                gradient_3x3_magnitude_u8_clamp_row(mode, a, b, c, width, dst_data);
                return;
            }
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
