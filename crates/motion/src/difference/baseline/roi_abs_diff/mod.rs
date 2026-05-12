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
            write_abs_diff_native_row(prev, current, dst);
            Some(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let prev = prev_row.data().get(..width.saturating_mul(2))?;
            let current = current_row.data().get(..width.saturating_mul(2))?;
            for ((prev, current), dst) in prev
                .chunks_exact(2)
                .zip(current.chunks_exact(2))
                .zip(dst.iter_mut())
            {
                *dst = current[0].abs_diff(prev[0]);
            }
            Some(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = prev_row.data().get(..width.saturating_mul(bpp))?;
                let current = current_row.data().get(..width.saturating_mul(bpp))?;
                write_abs_diff_packed_same_layout(prev, current, prev_channels, dst);
                return Some(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
            let current = current_row
                .data()
                .get(..width.saturating_mul(current_bpp))?;
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = current.abs_diff(prev);
            }
            Some(())
        }
        _ => None,
    }
}

#[inline(always)]
pub(crate) fn write_abs_diff_native_row(prev: &[u8], current: &[u8], dst: &mut [u8]) {
    debug_assert!(prev.len() >= dst.len());
    debug_assert!(current.len() >= dst.len());
    for ((prev, current), dst) in prev.iter().zip(current.iter()).zip(dst.iter_mut()) {
        *dst = current.abs_diff(*prev);
    }
}

pub(crate) fn write_abs_diff_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    dst: &mut [u8],
) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            let bpp = channels.bytes_per_pixel();
            for ((prev, current), dst) in prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .zip(dst.iter_mut())
            {
                let prev_luma = packed_luma_rgb(prev[0], prev[1], prev[2]);
                let current_luma = packed_luma_rgb(current[0], current[1], current[2]);
                *dst = current_luma.abs_diff(prev_luma);
            }
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            let bpp = channels.bytes_per_pixel();
            for ((prev, current), dst) in prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .zip(dst.iter_mut())
            {
                let prev_luma = packed_luma_rgb(prev[2], prev[1], prev[0]);
                let current_luma = packed_luma_rgb(current[2], current[1], current[0]);
                *dst = current_luma.abs_diff(prev_luma);
            }
        }
    }
}
