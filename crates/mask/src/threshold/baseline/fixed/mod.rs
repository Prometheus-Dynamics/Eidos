pub(crate) use super::*;
/// Thresholds every row serially and returns the backend the row kernel used.
pub(crate) fn threshold_luma_rows(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let mut result = Ok(());
    let mut backend = CvBackendKind::Scalar;
    let derived = crate::derived_luma_vector::threshold_route(src.kind());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "source luma row is outside frame data",
            });
            return;
        };
        if let Some(row_backend) =
            threshold_luma_fast_slice(level, src_row, dst_row.data(), derived)
        {
            backend = row_backend;
            return;
        }
        backend = CvBackendKind::Scalar;
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(src.width()) {
            match src_row.value(x) {
                Ok(value) => *dst = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result.map(|()| backend)
}

/// Work hint of the fixed-level threshold rows: one compare per byte.
pub(crate) const FIXED_THRESHOLD_WORK_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound;

pub(crate) fn threshold_luma_frame(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let visible_bytes = src.width().saturating_mul(src.len());
    if !eidos_frame::row_execution::auto_prefers_rayon_with_hint(
        src.len(),
        visible_bytes,
        FIXED_THRESHOLD_WORK_HINT,
    ) && threshold_luma_tightly_packed(level, src, dst)?
    {
        return Ok(eidos_frame::row_execution::ExecutionSummary::serial());
    }

    let derived = crate::derived_luma_vector::threshold_route(src.kind());
    let rows = eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        FIXED_THRESHOLD_WORK_HINT,
        |y, dst_row| {
            let src_row = src.row(y)?;
            if threshold_luma_fast_slice(level, src_row, dst_row, derived).is_some() {
                return Ok(());
            }
            for (x, dst) in dst_row.iter_mut().enumerate().take(src.width()) {
                *dst = threshold_value(src_row.value(x)?, level);
            }
            Ok(())
        },
    )?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
}

/// Processes one contiguous native luma span when automatic scheduling has
/// already selected serial execution. Calling the established row kernel once
/// across the full plane removes per-row dispatch while retaining its exact
/// scalar, portable SIMD, x86, or NEON implementation and tail semantics.
fn threshold_luma_tightly_packed(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<bool> {
    if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return Ok(false);
    }
    let Some(src_data) = src.contiguous_data() else {
        return Ok(false);
    };
    let width = src.width();
    let height = src.len();
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "threshold contiguous visible byte count overflowed",
        })?;
    let shape = dst.plane_shape(0)?;
    if shape.height != height || shape.row_bytes != width || shape.stride != width {
        return Ok(false);
    }
    let src = src_data
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "threshold contiguous source is shorter than its visible span",
        })?;
    let mut planes = dst.planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "threshold destination has no writable plane",
        })?;
    let dst = plane
        .data()
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "threshold contiguous destination is shorter than its visible span",
        })?;
    let backend = eidos_frame::threshold_luma_native_row_with_backend(level, src, dst);
    eidos_frame::backend_tally::note(backend, visible_len);
    Ok(true)
}

/// Thresholds one row through the eidos-frame row kernels, or the derived
/// luma vector rows where `derived` ([`crate::derived_luma_vector::threshold_route`]
/// of the frame) holds, and returns the backend that ran, or `None` when
/// the row needs the per-sample fallback.
pub(crate) fn threshold_luma_fast_slice(
    level: u8,
    src_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut [u8],
    derived: bool,
) -> Option<CvBackendKind> {
    let width = src_row.width();
    let dst = dst_row.get_mut(..width)?;
    if level == 0 {
        dst.fill(255);
        eidos_frame::backend_tally::note(CvBackendKind::Scalar, width);
        return Some(CvBackendKind::Scalar);
    }
    let kind = src_row.kind();
    if derived {
        let src = src_row
            .data()
            .get(..width.saturating_mul(crate::derived_luma_vector::derived_bytes(kind)))?;
        let backend = crate::derived_luma_vector::threshold_row(kind, level, src, dst)?;
        eidos_frame::backend_tally::note(backend, width);
        return Some(backend);
    }
    let backend = match src_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src_row.data().get(..width)?;
            eidos_frame::threshold_luma_native_row_with_backend(level, src, dst)
        }
        LumaSourceKind::Yuyv => {
            let src = src_row.data().get(..width.saturating_mul(2))?;
            eidos_frame::threshold_luma_strided_row_with_backend(level, 2, width, src, dst)
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let src = src_row.data().get(..width.saturating_mul(bpp))?;
            eidos_frame::threshold_packed_luma_row_with_backend(channels, level, width, src, dst)
        }
    };
    eidos_frame::backend_tally::note(backend, width);
    Some(backend)
}

#[inline]
pub(crate) fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
pub(crate) fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    eidos_frame::packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub(crate) fn threshold_luma_roi_rows(
    level: u8,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let mut result = Ok(());
    let derived = crate::derived_luma_vector::threshold_route(src.kind());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Ok(src_row) = src.row(y - roi.y as usize) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        let x0 = roi.x as usize;
        if let Ok(row) = src_row.as_luma_row()
            && threshold_luma_fast_slice(level, row, &mut dst_data[x0..], derived).is_some()
        {
            return;
        }
        for x in 0..roi.width as usize {
            let dst_x = x0 + x;
            match src_row.value(x) {
                Ok(value) => dst_data[dst_x] = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}
