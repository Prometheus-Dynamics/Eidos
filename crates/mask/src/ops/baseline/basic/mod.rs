pub(crate) use super::*;
/// Copies the ROI (or the whole mask) and returns the ROI copied.
pub(crate) fn copy_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<eidos_frame::FrameRoi> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: src_rows.row_bytes() as u32,
        height: src_rows.len() as u32,
    };
    let roi = roi.unwrap_or(bounds);
    validate_roi(bounds, roi)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "mask copy source row is outside data",
            });
            return;
        };
        let x0 = roi.x as usize;
        let width = roi.width as usize;
        if let Err(err) =
            eidos_frame::copy_u8_row(width, &src_row.data()[x0..], &mut dst_row.data()[x0..])
        {
            result = Err(err);
        }
    });
    result.map(|()| roi)
}

/// Fills the ROI (or the whole mask) and returns the ROI filled and the
/// backend the row fill ran.
pub(crate) fn fill_mask_rows(
    mask: &mut MaskFrame,
    value: u8,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<(eidos_frame::FrameRoi, CvBackendKind)> {
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: rows.row_bytes() as u32,
        height: rows.len() as u32,
    };
    let roi = roi.unwrap_or(bounds);
    validate_roi(bounds, roi)?;
    let value = if value == 0 { 0 } else { 255 };
    let mut backend = CvBackendKind::Scalar;
    rows.for_each_row_mut(|y, mut row| {
        if y >= roi.y as usize && y < (roi.y + roi.height) as usize {
            let x0 = roi.x as usize;
            backend = eidos_frame::fill_u8_row_with_backend(
                roi.width as usize,
                &mut row.data()[x0..],
                value,
            );
        }
    });
    Ok((roi, backend))
}

/// Writes `value` where `src` is set and returns the number of pixels written
/// and the backend the row kernel ran.
pub(crate) fn sparse_apply_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    value: u8,
) -> EidosResult<(u32, CvBackendKind)> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let value = if value == 0 { 0 } else { 255 };
    let mut changed = 0u32;
    let mut backend = CvBackendKind::Scalar;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse apply source row is outside data",
            });
            return;
        };
        let (row_changed, row_backend) = eidos_frame::sparse_apply_mask_row_with_backend(
            &src_row.data()[..width],
            &mut dst_row.data()[..width],
            value,
        );
        changed = changed.saturating_add(row_changed);
        backend = row_backend;
    });
    result.map(|()| (changed, backend))
}

pub(crate) fn validate_roi(
    bounds: eidos_frame::FrameRoi,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "mask ROI must have non-zero dimensions",
        });
    }
    if roi.x.saturating_add(roi.width) > bounds.width
        || roi.y.saturating_add(roi.height) > bounds.height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask ROI is outside mask bounds",
        });
    }
    Ok(())
}
