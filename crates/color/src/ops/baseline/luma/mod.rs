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
    // Rec.601 runs the vector rows on native lanes (x86, NEON); the portable
    // lanes lose to the scalar rows. On AVX2 the eidos-frame four-channel
    // kernel, a multiply-add over whole pixels that the lane layer cannot
    // express, measured faster than the channel split; it runs exactly when
    // dispatch selects AVX2, so that is the backend it reports.
    let lanes = crate::rows::lane_backend();
    let native = crate::rows::native_lanes();
    let frame_kernel = if native && bpp == 4 && lanes == CvBackendKind::X86Avx2 {
        Some(CvBackendKind::X86Avx2)
    } else if !native {
        // Without native lanes eidos-frame's rounded row runs its portable
        // `wide` prefix where that is preferred (on AArch64, where NEON is the
        // baseline); report what writes the pixels.
        #[cfg(feature = "simd")]
        let portable = eidos_frame::row_kernels::simd::packed_luma_is_preferred();
        #[cfg(not(feature = "simd"))]
        let portable = false;
        Some(if portable {
            CvBackendKind::PortableSimd
        } else {
            CvBackendKind::ScalarSpecialized
        })
    } else {
        None
    };
    eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        work_hint,
        |y, dst_row| {
            let src_row = src.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            })?;
            if coefficients == LumaCoefficients::Rec601 {
                let backend = if let Some(backend) = frame_kernel {
                    eidos_frame::packed_luma_row_rounded(channels, width, src_row.data(), dst_row);
                    backend
                } else {
                    crate::rows::rounded_luma_row(channels, width, src_row.data(), dst_row)
                };
                eidos_frame::backend_tally::note(backend, width);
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
            eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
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

/// Copies a single-plane source into `dst` on the calling thread: one copy
/// when both planes are tight, else row by row.
pub(crate) fn copy_single_plane_to_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
) -> EidosResult<()> {
    if let Some(src_data) = src.try_as_contiguous_visible_plane(0)?
        && let Some(dst_data) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)?
        && src_data.len() == dst_data.len()
    {
        dst_data.copy_from_slice(src_data);
        return Ok(());
    }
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
