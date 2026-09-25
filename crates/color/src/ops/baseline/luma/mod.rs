pub(crate) use super::*;
pub(crate) fn luma_frame_with_coefficients(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    coefficients: LumaCoefficients,
    work_hint: eidos_frame::row_execution::RowExecutionWorkHint,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let bpp = channels.bytes_per_pixel();
    eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        work_hint,
        |y, dst_row| {
            let src_row = src.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            })?;
            if coefficients == LumaCoefficients::Rec601 {
                eidos_frame::packed_luma_row_rounded(channels, width, src_row.data(), dst_row);
                return Ok(());
            }
            for (x, dst) in dst_row.iter_mut().enumerate().take(width) {
                let start = x * bpp;
                let pixel = src_row.data().get(start..start + bpp).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "packed color pixel is outside row data",
                    },
                )?;
                *dst = rgb8_to_luma(eidos_frame::read_rgb8(pixel, channels), coefficients);
            }
            Ok(())
        },
    )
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
