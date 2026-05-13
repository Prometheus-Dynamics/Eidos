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
        grayscale_arithmetic_slices(
            config,
            lhs.chunks_exact(2).map(|pixel| pixel[0]),
            rhs.chunks_exact(2).map(|pixel| pixel[0]),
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
        if config.op == GrayscaleArithmeticOp::AbsDiff {
            if let Some(threshold) = config.threshold {
                if threshold == 0 {
                    dst.fill(255);
                } else {
                    eidos_frame::packed_luma_difference_mask_row(
                        lhs_channels,
                        rhs_channels,
                        width,
                        eidos_frame::LumaDifferenceMode::Absolute,
                        threshold - 1,
                        lhs,
                        rhs,
                        dst,
                    );
                }
                return Some(());
            }
        }
        grayscale_arithmetic_packed_slices(config, lhs, lhs_channels, rhs, rhs_channels, dst);
        return Some(());
    }
    None
}

pub(crate) fn grayscale_arithmetic_packed_slices(
    config: GrayscaleArithmeticConfig,
    lhs: &[u8],
    lhs_channels: PackedChannels,
    rhs: &[u8],
    rhs_channels: PackedChannels,
    dst: &mut [u8],
) {
    let lhs_bpp = lhs_channels.bytes_per_pixel();
    let rhs_bpp = rhs_channels.bytes_per_pixel();
    let lhs_offsets = packed_rgb_offsets(lhs_channels);
    let rhs_offsets = packed_rgb_offsets(rhs_channels);
    match config.threshold {
        Some(threshold) => {
            for ((lhs, rhs), dst) in lhs
                .chunks_exact(lhs_bpp)
                .zip(rhs.chunks_exact(rhs_bpp))
                .zip(dst.iter_mut())
            {
                let value = grayscale_arithmetic_value(
                    config.op,
                    packed_luma_fast(lhs, lhs_offsets),
                    packed_luma_fast(rhs, rhs_offsets),
                );
                *dst = if value >= threshold { 255 } else { 0 };
            }
        }
        None => {
            for ((lhs, rhs), dst) in lhs
                .chunks_exact(lhs_bpp)
                .zip(rhs.chunks_exact(rhs_bpp))
                .zip(dst.iter_mut())
            {
                *dst = grayscale_arithmetic_value(
                    config.op,
                    packed_luma_fast(lhs, lhs_offsets),
                    packed_luma_fast(rhs, rhs_offsets),
                );
            }
        }
    }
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
    let r = pixel[offsets.0] as u16;
    let g = pixel[offsets.1] as u16;
    let b = pixel[offsets.2] as u16;
    ((77u16 * r + 150u16 * g + 29u16 * b) >> 8) as u8
}

pub(crate) fn grayscale_arithmetic_slices(
    config: GrayscaleArithmeticConfig,
    lhs: impl Iterator<Item = u8>,
    rhs: impl Iterator<Item = u8>,
    dst: &mut [u8],
) {
    match config.threshold {
        Some(threshold) => {
            for ((lhs, rhs), dst) in lhs.zip(rhs).zip(dst.iter_mut()) {
                let value = grayscale_arithmetic_value(config.op, lhs, rhs);
                *dst = if value >= threshold { 255 } else { 0 };
            }
        }
        None => {
            for ((lhs, rhs), dst) in lhs.zip(rhs).zip(dst.iter_mut()) {
                *dst = grayscale_arithmetic_value(config.op, lhs, rhs);
            }
        }
    }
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
