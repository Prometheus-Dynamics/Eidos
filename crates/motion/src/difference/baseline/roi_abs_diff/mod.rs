pub(crate) use super::*;
pub(crate) fn difference_roi_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let x_end = roi.x.saturating_add(roi.width).min(prev.width() as u32) as usize;
    let y_end = roi.y.saturating_add(roi.height).min(prev.len() as u32) as usize;
    let x_start = roi.x.min(prev.width() as u32) as usize;
    let y_start = roi.y.min(prev.len() as u32) as usize;
    dst.for_each_row_mut(|_, mut row| {
        row.data().fill(0);
    });
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < y_start || y >= y_end {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in x_start..x_end {
            dst_row.data()[x] = match difference_pixel(config, prev_row, current_row, x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
        }
    });
    result
}

pub(crate) fn write_abs_diff_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let dst_shape = dst.plane_shape(0)?;
    if prev.len() != current.len()
        || prev.width() != current.width()
        || prev.len() != dst_shape.height
        || prev.width() != dst_shape.row_bytes
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "absolute difference source luma and destination heatmap shapes differ",
        });
    }
    let visible_len =
        prev.width()
            .checked_mul(prev.len())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "absolute difference contiguous visible byte count overflowed",
            })?;
    if !eidos_frame::row_execution::auto_prefers_rayon(prev.len(), visible_len)
        && write_abs_diff_contiguous(prev, current, dst, visible_len)?
    {
        return Ok(eidos_frame::row_execution::ExecutionSummary::serial());
    }

    let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        let prev_row = prev.row(y)?;
        let current_row = current.row(y)?;
        if write_abs_diff_fast_row(prev_row, current_row, dst_row).is_some() {
            return Ok(());
        }
        for (x, dst) in dst_row.iter_mut().enumerate().take(prev.width()) {
            *dst = current_row.value(x)?.abs_diff(prev_row.value(x)?);
        }
        Ok(())
    })?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
}

/// Processes compatible tight source planes as one serial absolute-difference
/// kernel call. The automatic Rayon gate is checked by the caller first.
#[inline(never)]
fn write_abs_diff_contiguous(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    visible_len: usize,
) -> EidosResult<bool> {
    let prev_kind = prev.kind();
    let current_kind = current.kind();
    let (Some(prev), Some(current)) = (
        prev.contiguous_source_data(),
        current.contiguous_source_data(),
    ) else {
        return Ok(false);
    };
    let Some(dst) = dst.try_as_contiguous_visible_plane_mut(0)? else {
        return Ok(false);
    };
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "absolute difference contiguous destination is too short",
        })?;
    match (prev_kind, current_kind) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev
                .get(..visible_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous previous luma is too short",
                })?;
            let current = current
                .get(..visible_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous current luma is too short",
                })?;
            eidos_frame::grayscale_arithmetic_native_row(
                eidos_frame::GrayscaleArithmeticMode::AbsDiff,
                None,
                current,
                prev,
                dst,
            );
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let source_len =
                visible_len
                    .checked_mul(2)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "absolute difference contiguous YUYV byte count overflowed",
                    })?;
            let prev = prev
                .get(..source_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous previous YUYV data is too short",
                })?;
            let current = current
                .get(..source_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous current YUYV data is too short",
                })?;
            eidos_frame::grayscale_arithmetic_strided_row(
                eidos_frame::GrayscaleArithmeticMode::AbsDiff,
                None,
                2,
                visible_len,
                current,
                prev,
                dst,
            );
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_len = visible_len
                .checked_mul(prev_channels.bytes_per_pixel())
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous previous packed byte count overflowed",
                })?;
            let current_len = visible_len
                .checked_mul(current_channels.bytes_per_pixel())
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous current packed byte count overflowed",
                })?;
            let prev = prev
                .get(..prev_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous previous packed data is too short",
                })?;
            let current = current
                .get(..current_len)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "absolute difference contiguous current packed data is too short",
                })?;
            eidos_frame::abs_diff_packed_luma_pair_row(
                prev_channels,
                current_channels,
                visible_len,
                prev,
                current,
                dst,
            );
        }
        _ => return Ok(false),
    }
    Ok(true)
}

pub(crate) fn write_abs_diff_roi_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let x_end = roi.x.saturating_add(roi.width).min(prev.width() as u32) as usize;
    let y_end = roi.y.saturating_add(roi.height).min(prev.len() as u32) as usize;
    let x_start = roi.x.min(prev.width() as u32) as usize;
    let y_start = roi.y.min(prev.len() as u32) as usize;
    dst.for_each_row_mut(|_, mut row| {
        row.data().fill(0);
    });
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < y_start || y >= y_end {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in x_start..x_end {
            dst_row.data()[x] = match (prev_row.value(x), current_row.value(x)) {
                (Ok(prev), Ok(current)) => current.abs_diff(prev),
                (Err(err), _) | (_, Err(err)) => {
                    result = Err(err);
                    return;
                }
            };
        }
    });
    result
}

pub(crate) fn write_abs_diff_fast_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    dst_row: &mut [u8],
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.get_mut(..width)?;
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev_row.data().get(..width)?;
            let current = current_row.data().get(..width)?;
            eidos_frame::abs_diff_u8_row(width, current, prev, dst).ok()?;
            Some(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let prev = prev_row.data().get(..width.saturating_mul(2))?;
            let current = current_row.data().get(..width.saturating_mul(2))?;
            eidos_frame::grayscale_arithmetic_strided_row(
                eidos_frame::GrayscaleArithmeticMode::AbsDiff,
                None,
                2,
                width,
                prev,
                current,
                dst,
            );
            Some(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
            let current = current_row
                .data()
                .get(..width.saturating_mul(current_bpp))?;
            eidos_frame::abs_diff_packed_luma_pair_row(
                prev_channels,
                current_channels,
                width,
                prev,
                current,
                dst,
            );
            Some(())
        }
        _ => None,
    }
}
