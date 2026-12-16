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

/// Work hint of the fixed-level threshold rows: one compare per byte, or a
/// luma decode and a compare. Light native work rather than a copy: past
/// the light-kernel gate, 720p rows ran 1.4x (native) and 3x (RGB24) faster
/// on four Rayon workers than serially, where copies tie (Ryzen 9 5900X);
/// AArch64 keeps its light-native per-worker gate.
pub(crate) const FIXED_THRESHOLD_WORK_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::LightNative;

pub(crate) fn threshold_luma_frame(
    level: u8,
    src: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let derived = crate::derived_luma_vector::threshold_route(src.kind());
    let width = src.width();
    let kind = src.kind();
    let bytes_per_pixel = crate::derived_luma_vector::derived_bytes(kind);
    let tight = src.contiguous_source_data();
    let rows = eidos_frame::row_execution::for_each_visible_band_mut_with_policy_and_hint(
        dst,
        0,
        eidos_frame::row_execution::light_kernel_policy(width * src.len()),
        FIXED_THRESHOLD_WORK_HINT,
        |start, mut band| {
            let (count, stride) = (band.len(), band.stride());
            let data = band.data_mut();
            // Tight source and mask rows form one span the row kernels take
            // in a single call.
            if stride == width
                && let Some(tight) = tight
            {
                let pixels = count * width;
                let begin = start * width * bytes_per_pixel;
                if let Some(span) = tight.get(begin..begin + pixels * bytes_per_pixel)
                    && threshold_luma_span(level, kind, pixels, span, &mut data[..pixels], derived)
                        .is_some()
                {
                    return Ok(());
                }
            }
            for row in 0..count {
                let src_row = src.row(start + row)?;
                let dst_row = &mut data[row * stride..row * stride + width];
                if threshold_luma_fast_slice(level, src_row, dst_row, derived).is_some() {
                    continue;
                }
                for (x, dst) in dst_row.iter_mut().enumerate() {
                    *dst = threshold_value(src_row.value(x)?, level);
                }
            }
            Ok(())
        },
    )?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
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
    threshold_luma_span(
        level,
        src_row.kind(),
        width,
        src_row.data(),
        dst_row.get_mut(..width)?,
        derived,
    )
}

/// [`threshold_luma_fast_slice`] over `pixels` pixels of `kind` luma stored
/// in `src`, one row or several tight rows.
fn threshold_luma_span(
    level: u8,
    kind: LumaSourceKind,
    pixels: usize,
    src: &[u8],
    dst: &mut [u8],
    derived: bool,
) -> Option<CvBackendKind> {
    let dst = dst.get_mut(..pixels)?;
    if level == 0 {
        dst.fill(255);
        eidos_frame::backend_tally::note(CvBackendKind::Scalar, pixels);
        return Some(CvBackendKind::Scalar);
    }
    if derived {
        let src =
            src.get(..pixels.saturating_mul(crate::derived_luma_vector::derived_bytes(kind)))?;
        let backend = crate::derived_luma_vector::threshold_row(kind, level, src, dst)?;
        eidos_frame::backend_tally::note(backend, pixels);
        return Some(backend);
    }
    let backend = match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src.get(..pixels)?;
            eidos_frame::threshold_luma_native_row_with_backend(level, src, dst)
        }
        LumaSourceKind::Yuyv => {
            let src = src.get(..pixels.saturating_mul(2))?;
            eidos_frame::threshold_luma_strided_row_with_backend(level, 2, pixels, src, dst)
        }
        LumaSourceKind::Uyvy => {
            let src = src.get(..pixels.saturating_mul(2))?;
            for (dst, pixel) in dst.iter_mut().zip(src.chunks_exact(2)) {
                *dst = if pixel[1] >= level { 255 } else { 0 };
            }
            CvBackendKind::Scalar
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let src = src.get(..pixels.saturating_mul(bpp))?;
            eidos_frame::threshold_packed_luma_row_with_backend(channels, level, pixels, src, dst)
        }
    };
    eidos_frame::backend_tally::note(backend, pixels);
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
