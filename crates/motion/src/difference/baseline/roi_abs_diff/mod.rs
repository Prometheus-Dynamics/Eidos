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
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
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
        if write_abs_diff_fast_row(prev_row, current_row, &mut dst_row).is_some() {
            return;
        }
        for x in 0..prev.width() {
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
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev_row.data().get(..width)?;
            let current = current_row.data().get(..width)?;
            eidos_frame::grayscale_arithmetic_native_row(
                eidos_frame::GrayscaleArithmeticMode::AbsDiff,
                None,
                prev,
                current,
                dst,
            );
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
