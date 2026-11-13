pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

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
/// narrowing passes lose on every layout (up to 35% for YUYV). On `wide`
/// they win on packed color, and on x86-64 also on native and YUYV rows
/// (0.98-1.27x, Myra 1080p-class cells); the CM5 is untimed there since the
/// kernels read the model in widened lane order, so it keeps those rows.
/// Both routes read native and YUYV luma in place and copy packed luma into
/// the destination once.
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
                native: cfg!(target_arch = "x86_64"),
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

/// The luma of `source_row`: native and YUYV rows in place, UYVY and packed
/// color copied into `dst`.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn row_luma<'a>(
    source_row: eidos_frame::LumaRow<'a>,
    dst: &mut [u8],
) -> EidosResult<vector::RowLuma<'a>> {
    let (bytes, wrap): (usize, fn(&'a [u8]) -> vector::RowLuma<'a>) = match source_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => (dst.len(), vector::RowLuma::Source),
        LumaSourceKind::Yuyv => (2 * dst.len(), vector::RowLuma::Yuyv),
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            source_row.copy_luma_to(dst)?;
            return Ok(vector::RowLuma::InDestination);
        }
    };
    source_row
        .data()
        .get(..bytes)
        .map(wrap)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "background source row is shorter than visible width",
        })
}

/// Seeds one model row from the source luma: `mean` takes the luma,
/// `variance` (when given) its initial value, and `dst` is cleared.
pub(crate) fn seed_model_row(
    source_row: eidos_frame::LumaRow<'_>,
    mean: &mut [f32],
    variance: Option<(&mut [f32], f32)>,
    dst: &mut [u8],
    route: ModelRoute,
) -> EidosResult<()> {
    let vector = route.vector(source_row);
    let luma = row_luma(source_row, dst)?;
    if vector {
        vector::seed_row(luma, mean, variance, dst);
        return Ok(());
    }
    match luma {
        vector::RowLuma::Source(src) => {
            for (mean, &value) in mean.iter_mut().zip(src) {
                *mean = f32::from(value);
            }
        }
        vector::RowLuma::Yuyv(src) => {
            for (mean, pixel) in mean.iter_mut().zip(src.chunks_exact(2)) {
                *mean = f32::from(pixel[0]);
            }
        }
        vector::RowLuma::InDestination => {
            for (mean, &value) in mean.iter_mut().zip(dst.iter()) {
                *mean = f32::from(value);
            }
        }
    }
    if let Some((variance, initial)) = variance {
        variance.fill(initial);
    }
    dst.fill(0);
    Ok(())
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
        vector::RowLuma::Yuyv(src) => {
            for ((background, dst), pixel) in model
                .iter_mut()
                .zip(dst.iter_mut())
                .zip(src.chunks_exact(2))
            {
                update_average_pixel(f32::from(pixel[0]), background, dst, alpha, threshold);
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
    let luma = row_luma(source_row, dst)?;
    if vector {
        vector::update_variance_row(luma, mean, variance, dst, params);
        return Ok(());
    }
    let models = mean.iter_mut().zip(variance.iter_mut());
    match luma {
        vector::RowLuma::Yuyv(src) => {
            for (((mean, variance), dst), pixel) in
                models.zip(dst.iter_mut()).zip(src.chunks_exact(2))
            {
                update_variance_pixel(f32::from(pixel[0]), mean, variance, dst, params);
            }
        }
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
