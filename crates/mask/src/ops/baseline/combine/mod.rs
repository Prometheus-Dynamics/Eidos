pub(crate) use super::*;
pub(crate) fn combine_rows(
    op: MaskCombineOp,
    lhs: eidos_core::VisibleRows<'_>,
    rhs: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if lhs.len() != rhs.len()
        || lhs.len() != dst.len()
        || lhs.row_bytes() != rhs.row_bytes()
        || lhs.row_bytes() != dst.row_bytes()
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask combine inputs and destination shapes differ",
        });
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(lhs_row) = lhs.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "left mask row is outside frame data",
            });
            return;
        };
        let Some(rhs_row) = rhs.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "right mask row is outside frame data",
            });
            return;
        };
        for ((lhs, rhs), dst) in lhs_row
            .data()
            .iter()
            .zip(rhs_row.data())
            .zip(dst_row.data().iter_mut())
        {
            *dst = combine_value(op, *lhs, *rhs);
        }
    });
    result
}
