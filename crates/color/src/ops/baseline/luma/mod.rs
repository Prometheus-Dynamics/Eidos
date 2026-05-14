pub(crate) use super::*;
pub(crate) fn luma_rows_with_coefficients(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    coefficients: LumaCoefficients,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            });
            return;
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "packed color pixel is outside row data",
                });
                return;
            };
            let rgb = eidos_frame::read_rgb8(pixel, channels);
            *dst = rgb8_to_luma(rgb, coefficients);
        }
    });
    result
}

pub(crate) fn luma_roi(
    channels: PackedChannels,
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
    roi: FrameRoi,
    coefficients: LumaCoefficients,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma ROI source row is outside frame data",
            });
            return;
        };
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "luma ROI pixel is outside frame data",
                });
                return;
            };
            dst_row.data()[x] = rgb8_to_luma(eidos_frame::read_rgb8(pixel, channels), coefficients);
        }
    });
    result
}

pub(crate) fn copy_single_plane_to_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
) -> EidosResult<()> {
    let width = src.plane_shape(0)?.width;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Bayer luma source row is outside frame data",
            });
            return;
        };
        result = eidos_frame::copy_u8_row(width, src_row.data(), dst_row.data()).map(|_| ());
    });
    result
}
