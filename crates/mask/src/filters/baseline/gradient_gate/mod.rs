pub(crate) use super::*;
pub(crate) fn gate_mask_by_gradient(
    mask: &mut MaskFrame,
    gradient: &MaskFrame,
    min_gradient: u8,
) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let gradient_rows = gradient.as_frame().visible_rows(0)?;
    let mut mask_rows = mask.as_frame_mut().visible_rows_mut(0)?;
    mask_rows.for_each_row_mut(|y, mut row| {
        if let Some(gradient_row) = gradient_rows.row(y) {
            for x in 0..width {
                if row.data()[x] != 0 && gradient_row.data()[x] < min_gradient {
                    row.data()[x] = 0;
                }
            }
        }
    });
    Ok(())
}
