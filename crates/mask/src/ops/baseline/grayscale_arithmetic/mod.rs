pub(crate) use super::*;
pub(crate) fn grayscale_arithmetic_rows(
    config: GrayscaleArithmeticConfig,
    lhs: eidos_frame::LumaRows<'_>,
    rhs: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if lhs.len() != rhs.len()
        || lhs.width() != rhs.width()
        || lhs.len() != dst.len()
        || lhs.width() != dst.row_bytes()
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "grayscale arithmetic source luma and destination mask shapes differ",
        });
    }
    let width = lhs.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let lhs_row = match lhs.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let rhs_row = match rhs.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if grayscale_arithmetic_fast_row(config, lhs_row, rhs_row, &mut dst_row).is_some() {
            return;
        }
        for x in 0..width {
            let lhs_value = match lhs_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let rhs_value = match rhs_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let value = grayscale_arithmetic_value(config.op, lhs_value, rhs_value);
            dst_row.data()[x] = match config.threshold {
                Some(threshold) => {
                    if value >= threshold {
                        255
                    } else {
                        0
                    }
                }
                None => value,
            };
        }
    });
    result
}

pub(crate) fn grayscale_arithmetic_fast_row(
    config: GrayscaleArithmeticConfig,
    lhs_row: eidos_frame::LumaRow<'_>,
    rhs_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = lhs_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let lhs = lhs_row.data().get(..width)?;
        let rhs = rhs_row.data().get(..width)?;
        eidos_frame::grayscale_arithmetic_native_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let lhs = lhs_row.data().get(..width.saturating_mul(2))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(2))?;
        eidos_frame::grayscale_arithmetic_strided_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            2,
            width,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    if let (LumaSourceKind::PackedColor(lhs_channels), LumaSourceKind::PackedColor(rhs_channels)) =
        (lhs_row.kind(), rhs_row.kind())
    {
        let lhs_bpp = lhs_channels.bytes_per_pixel();
        let rhs_bpp = rhs_channels.bytes_per_pixel();
        let lhs = lhs_row.data().get(..width.saturating_mul(lhs_bpp))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(rhs_bpp))?;
        eidos_frame::grayscale_arithmetic_packed_luma_pair_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            lhs_channels,
            rhs_channels,
            width,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    None
}

pub(crate) fn grayscale_arithmetic_value(op: GrayscaleArithmeticOp, lhs: u8, rhs: u8) -> u8 {
    match op {
        GrayscaleArithmeticOp::AbsDiff => lhs.abs_diff(rhs),
        GrayscaleArithmeticOp::SaturatingAdd => lhs.saturating_add(rhs),
        GrayscaleArithmeticOp::SaturatingSubtract => lhs.saturating_sub(rhs),
        GrayscaleArithmeticOp::Min => lhs.min(rhs),
        GrayscaleArithmeticOp::Max => lhs.max(rhs),
    }
}

#[inline]
pub(crate) fn grayscale_arithmetic_mode(
    op: GrayscaleArithmeticOp,
) -> eidos_frame::GrayscaleArithmeticMode {
    match op {
        GrayscaleArithmeticOp::AbsDiff => eidos_frame::GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticOp::SaturatingAdd => eidos_frame::GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticOp::SaturatingSubtract => {
            eidos_frame::GrayscaleArithmeticMode::SaturatingSubtract
        }
        GrayscaleArithmeticOp::Min => eidos_frame::GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticOp::Max => eidos_frame::GrayscaleArithmeticMode::Max,
    }
}
