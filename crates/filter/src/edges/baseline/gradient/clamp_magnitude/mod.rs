use super::*;
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn gradient_clamp_strided_row(
    src: &LumaRows<'_>,
    y: usize,
    plan: GradientKernelPlan,
    stride: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let rows = clamp_triplet(src, y, height)?;
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    if !rows_have_strided_width([a, b, c], width, stride) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "gradient source row is shorter than visible width",
        });
    }
    let dst = dst
        .get_mut(..width)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "gradient destination row is shorter than visible width",
        })?;
    if width == 0 {
        return Ok(());
    }
    if stride == 1 {
        let mode = match gradient_clamp_kind(plan) {
            GradientClampKind::Sobel => Some(Gradient3x3MagnitudeMode::Sobel),
            GradientClampKind::Prewitt => Some(Gradient3x3MagnitudeMode::Prewitt),
            GradientClampKind::Scharr => Some(Gradient3x3MagnitudeMode::Scharr),
            GradientClampKind::Generic => None,
        };
        if let Some(mode) = mode {
            gradient_3x3_magnitude_u8_clamp_row(mode, a, b, c, width, dst);
            return Ok(());
        }
    }
    match gradient_clamp_kind(plan) {
        GradientClampKind::Sobel => {
            dst[0] = sobel_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
            for (x, out) in dst
                .iter_mut()
                .enumerate()
                .take(width.saturating_sub(1))
                .skip(1)
            {
                *out = sobel_strided(a, b, c, x - 1, x, x + 1, stride);
            }
            if width > 1 {
                let x = width - 1;
                dst[x] = sobel_strided(a, b, c, x - 1, x, x, stride);
            }
        }
        GradientClampKind::Prewitt => {
            dst[0] = prewitt_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
            for (x, out) in dst
                .iter_mut()
                .enumerate()
                .take(width.saturating_sub(1))
                .skip(1)
            {
                *out = prewitt_strided(a, b, c, x - 1, x, x + 1, stride);
            }
            if width > 1 {
                let x = width - 1;
                dst[x] = prewitt_strided(a, b, c, x - 1, x, x, stride);
            }
        }
        GradientClampKind::Scharr => {
            dst[0] = scharr_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
            for (x, out) in dst
                .iter_mut()
                .enumerate()
                .take(width.saturating_sub(1))
                .skip(1)
            {
                *out = scharr_strided(a, b, c, x - 1, x, x + 1, stride);
            }
            if width > 1 {
                let x = width - 1;
                dst[x] = scharr_strided(a, b, c, x - 1, x, x, stride);
            }
        }
        GradientClampKind::Generic => {
            for (x, dst) in dst.iter_mut().enumerate() {
                let (gx, gy) = gradient_components_clamp(rows, x, width, plan);
                *dst = gradient_magnitude(gx, gy, plan.divisor);
            }
        }
    }
    Ok(())
}
