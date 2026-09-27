pub(crate) use super::*;
/// Clears mask pixels whose gradient is below `min_gradient` and returns the
/// backend the row gate ran.
pub(crate) fn gate_mask_by_gradient(
    mask: &mut MaskFrame,
    gradient: &MaskFrame,
    min_gradient: u8,
) -> EidosResult<CvBackendKind> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let gradient_rows = gradient.as_frame().visible_rows(0)?;
    let mut mask_rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let mut backend = CvBackendKind::Scalar;
    mask_rows.for_each_row_mut(|y, mut row| {
        if let Some(gradient_row) = gradient_rows.row(y) {
            backend = eidos_frame::gate_mask_by_threshold_row_with_backend(
                &mut row.data()[..width],
                &gradient_row.data()[..width],
                min_gradient,
            );
        }
    });
    Ok(backend)
}
