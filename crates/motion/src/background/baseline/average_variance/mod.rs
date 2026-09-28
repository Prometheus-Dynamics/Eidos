pub(crate) use super::*;

mod vector;

#[derive(Clone, Copy)]
pub(crate) struct VarianceUpdateParams {
    pub(crate) alpha: f32,
    pub(crate) variance_alpha: f32,
    pub(crate) absolute_threshold: f32,
    pub(crate) sigma_threshold: f32,
}

/// Which rows the model updates run on the vector layer, chosen once per
/// frame from the backend `dispatch` selects.
///
/// Measured against the plain per-pixel loops, which LLVM vectorizes
/// itself: on the portable arrays the `f32` lanes with their widening and
/// narrowing passes lose on every layout (up to 35% for YUYV), and on
/// `wide` they lose 5-20% on native and YUYV rows but win on packed color.
/// Scalar rows read native and YUYV luma in place and copy packed luma
/// into the destination once, then loop.
#[derive(Clone, Copy)]
pub(crate) struct ModelRoute {
    /// Native, NV12 and YUYV rows.
    native: bool,
    /// Packed color rows.
    derived: bool,
}

impl ModelRoute {
    pub(crate) fn select() -> Self {
        match eidos_frame::window_stats::dispatched_backend() {
            eidos_core::CvBackendKind::ScalarSpecialized => Self {
                native: false,
                derived: false,
            },
            eidos_core::CvBackendKind::PortableSimd => Self {
                native: false,
                derived: true,
            },
            _ => Self {
                native: true,
                derived: true,
            },
        }
    }

    fn vector(self, source_row: eidos_frame::LumaRow<'_>) -> bool {
        if matches!(
            source_row.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv
        ) {
            self.native
        } else {
            self.derived
        }
    }
}

/// The luma of `source_row`: native rows in place, others copied into `dst`.
fn row_luma<'a>(
    source_row: eidos_frame::LumaRow<'a>,
    dst: &mut [u8],
) -> EidosResult<vector::RowLuma<'a>> {
    if !matches!(
        source_row.kind(),
        LumaSourceKind::Native | LumaSourceKind::Nv12
    ) {
        source_row.copy_luma_to(dst)?;
        return Ok(vector::RowLuma::InDestination);
    }
    source_row
        .data()
        .get(..dst.len())
        .map(vector::RowLuma::Source)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "background source row is shorter than visible width",
        })
}

/// Updates one row of a running-average model with the always-adapt,
/// no-shadow policy.
pub(crate) fn update_average_adapt_always_row(
    source_row: eidos_frame::LumaRow<'_>,
    model: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    threshold: f32,
    route: ModelRoute,
) -> EidosResult<()> {
    let vector = route.vector(source_row);
    if !vector && source_row.kind() == LumaSourceKind::Yuyv {
        // Reading luma in place beats copying it out first.
        for ((background, dst), pixel) in model
            .iter_mut()
            .zip(dst.iter_mut())
            .zip(source_row.data().chunks_exact(2))
        {
            update_average_pixel(f32::from(pixel[0]), background, dst, alpha, threshold);
        }
        return Ok(());
    }
    let luma = row_luma(source_row, dst)?;
    if vector {
        vector::update_average_row(luma, model, dst, alpha, threshold);
        return Ok(());
    }
    match luma {
        vector::RowLuma::Source(src) => {
            for ((background, dst), &value) in model.iter_mut().zip(dst.iter_mut()).zip(src) {
                update_average_pixel(f32::from(value), background, dst, alpha, threshold);
            }
        }
        vector::RowLuma::InDestination => {
            for (background, dst) in model.iter_mut().zip(dst.iter_mut()) {
                update_average_pixel(f32::from(*dst), background, dst, alpha, threshold);
            }
        }
    }
    Ok(())
}

#[inline(always)]
pub(crate) fn update_average_pixel(
    current: f32,
    background: &mut f32,
    dst: &mut u8,
    alpha: f32,
    threshold: f32,
) {
    let diff = current - *background;
    *background += alpha * diff;
    *dst = if diff.abs() > threshold { 255 } else { 0 };
}

/// Updates one row of a running-variance model with the always-adapt,
/// no-shadow policy.
pub(crate) fn update_variance_adapt_always_row(
    source_row: eidos_frame::LumaRow<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut [u8],
    params: VarianceUpdateParams,
    route: ModelRoute,
) -> EidosResult<()> {
    let vector = route.vector(source_row);
    let models = mean.iter_mut().zip(variance.iter_mut());
    if !vector && source_row.kind() == LumaSourceKind::Yuyv {
        // Reading luma in place beats copying it out first.
        for (((mean, variance), dst), pixel) in models
            .zip(dst.iter_mut())
            .zip(source_row.data().chunks_exact(2))
        {
            update_variance_pixel(f32::from(pixel[0]), mean, variance, dst, params);
        }
        return Ok(());
    }
    let luma = row_luma(source_row, dst)?;
    if vector {
        vector::update_variance_row(luma, mean, variance, dst, params);
        return Ok(());
    }
    match luma {
        vector::RowLuma::Source(src) => {
            for (((mean, variance), dst), &value) in models.zip(dst.iter_mut()).zip(src) {
                update_variance_pixel(f32::from(value), mean, variance, dst, params);
            }
        }
        vector::RowLuma::InDestination => {
            for ((mean, variance), dst) in models.zip(dst.iter_mut()) {
                update_variance_pixel(f32::from(*dst), mean, variance, dst, params);
            }
        }
    }
    Ok(())
}

#[inline(always)]
pub(crate) fn update_variance_pixel(
    current: f32,
    mean: &mut f32,
    variance: &mut f32,
    dst: &mut u8,
    params: VarianceUpdateParams,
) {
    let diff = current - *mean;
    let sigma_gate = params.sigma_threshold * variance.max(0.0).sqrt();
    let changed = diff.abs() > params.absolute_threshold.max(sigma_gate);
    *mean += params.alpha * diff;
    let updated_diff = current - *mean;
    *variance += params.variance_alpha * (updated_diff * updated_diff - *variance);
    *variance = variance.max(0.0);
    *dst = if changed { 255 } else { 0 };
}
