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
        let mode = match op {
            MaskCombineOp::And => eidos_frame::BinaryMaskCombineMode::And,
            MaskCombineOp::Or => eidos_frame::BinaryMaskCombineMode::Or,
            MaskCombineOp::Xor => eidos_frame::BinaryMaskCombineMode::Xor,
            MaskCombineOp::Subtract => eidos_frame::BinaryMaskCombineMode::Subtract,
            MaskCombineOp::Replace => eidos_frame::BinaryMaskCombineMode::Replace,
        };
        eidos_frame::combine_binary_mask_row(mode, lhs_row.data(), rhs_row.data(), dst_row.data());
    });
    result
}
