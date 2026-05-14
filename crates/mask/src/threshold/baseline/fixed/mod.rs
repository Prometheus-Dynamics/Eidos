pub(crate) use super::*;
pub(crate) fn threshold_luma_rows(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "source luma row is outside frame data",
            });
            return;
        };
        if threshold_luma_fast_row(level, src_row, &mut dst_row).is_some() {
            return;
        }
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(src.width()) {
            match src_row.value(x) {
                Ok(value) => *dst = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(crate) fn threshold_luma_fast_row(
    level: u8,
    src_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    threshold_luma_fast_slice(level, src_row, dst_row.data())
}

pub(crate) fn threshold_luma_fast_slice(
    level: u8,
    src_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut [u8],
) -> Option<()> {
    let width = src_row.width();
    let dst = dst_row.get_mut(..width)?;
    if level == 0 {
        dst.fill(255);
        return Some(());
    }
    match src_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src_row.data().get(..width)?;
            eidos_frame::threshold_luma_native_row(level, src, dst);
            Some(())
        }
        LumaSourceKind::Yuyv => {
            let src = src_row.data().get(..width.saturating_mul(2))?;
            eidos_frame::threshold_luma_strided_row(level, 2, width, src, dst);
            Some(())
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let src = src_row.data().get(..width.saturating_mul(bpp))?;
            eidos_frame::threshold_packed_luma_row(channels, level, width, src, dst);
            Some(())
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
    eidos_frame::packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub(crate) fn threshold_luma_roi_rows(
    level: u8,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Ok(src_row) = src.row(y - roi.y as usize) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        let x0 = roi.x as usize;
        if let Ok(row) = src_row.as_luma_row() {
            if threshold_luma_fast_slice(level, row, &mut dst_data[x0..]).is_some() {
                return;
            }
        }
        for x in 0..roi.width as usize {
            let dst_x = x0 + x;
            match src_row.value(x) {
                Ok(value) => dst_data[dst_x] = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}
