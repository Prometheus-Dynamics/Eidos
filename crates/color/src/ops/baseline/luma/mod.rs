pub(crate) use super::*;
use eidos_core::FrameLeaseCompat as _;
pub(crate) fn luma_frame_with_coefficients(
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    coefficients: LumaCoefficients,
    work_hint: eidos_frame::row_execution::RowExecutionWorkHint,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let bpp = channels.bytes_per_pixel();
    // Rec.601 runs the vector rows per `luma_lanes`. On AVX2 the eidos-frame four-channel
    // kernel, a multiply-add over whole pixels that the lane layer cannot
    // express, measured faster than the channel split; it runs exactly when
    // dispatch selects AVX2, so that is the backend it reports.
    let lanes = crate::rows::lane_backend();
    let on_lanes = crate::rows::luma_lanes();
    let frame_kernel = if on_lanes && bpp == 4 && lanes == CvBackendKind::X86Avx2 {
        Some(CvBackendKind::X86Avx2)
    } else if !on_lanes {
        // Off the lanes eidos-frame's rounded row runs its portable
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
    // Converts `pixels` pixels: a row, or a band of whole rows.
    let convert = |pixels: usize, src: &[u8], dst: &mut [u8]| -> EidosResult<()> {
        if coefficients == LumaCoefficients::Rec601 {
            let backend = if let Some(backend) = frame_kernel {
                eidos_frame::packed_luma_row_rounded(channels, pixels, src, dst);
                backend
            } else {
                crate::rows::rounded_luma_row(channels, pixels, src, dst)
            };
            eidos_frame::backend_tally::note(backend, pixels);
            return Ok(());
        }
        for (x, dst) in dst.iter_mut().enumerate().take(pixels) {
            let start = x * bpp;
            let pixel = src
                .get(start..start + bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed color pixel is outside row data",
                })?;
            *dst = rgb8_to_luma(eidos_frame::read_rgb8(pixel, channels), coefficients);
        }
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, pixels);
        Ok(())
    };
    // Tight frames convert as whole-row bands, sparing the per-row setup.
    if let Some(src_plane) = src.try_as_contiguous_visible_plane(0)?
        && let Some(mut dst_plane) = dst.try_as_contiguous_visible_plane_mut(0)?
    {
        let src_row_bytes = width * bpp;
        return eidos_frame::row_execution::for_each_tight_band_mut(
            dst_plane.data(),
            src.plane_shape(0)?.height,
            width,
            eidos_frame::row_execution::RowExecutionPolicy::Auto,
            work_hint,
            |band, dst| {
                let src = &src_plane[band.start * src_row_bytes..band.end * src_row_bytes];
                convert(band.len() * width, src, dst)
            },
        );
    }
    let src = src.visible_rows(0)?;
    eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        work_hint,
        |y, dst_row| {
            let src_row = src.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            })?;
            convert(width, src_row.data(), dst_row)
        },
    )
    .map(eidos_frame::row_execution::ExecutionSummary::from)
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

/// Copies a single-plane source into `dst`: tight planes as whole-row
/// bands, else row by row on the calling thread.
pub(crate) fn copy_single_plane_to_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    if let Some(src_data) = src.try_as_contiguous_visible_plane(0)?
        && let Some(mut dst_data) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)?
    {
        let dst_slice = dst_data.data();
        if src_data.len() == dst_slice.len() {
            // A copy is the lightest row: Rayon's per-call cost outweighs it
            // below about 3 MiB (packed 720p copies tied, 1080p ones ran 1.4x
            // faster on 4 workers).
            let shape = src.plane_shape(0)?;
            return eidos_frame::row_execution::for_each_tight_band_mut(
                dst_slice,
                shape.height,
                shape.row_bytes,
                eidos_frame::row_execution::auto_policy_with_min_bytes(
                    src_data.len(),
                    3 * 1024 * 1024,
                ),
                eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
                |band, dst| {
                    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                    if eidos_frame::rvv::copy_bytes(
                        &src_data[band.start * shape.row_bytes..band.end * shape.row_bytes],
                        dst,
                    ) {
                        return Ok(());
                    }
                    dst.copy_from_slice(
                        &src_data[band.start * shape.row_bytes..band.end * shape.row_bytes],
                    );
                    Ok(())
                },
            );
        }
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
    result.map(|()| eidos_frame::row_execution::ExecutionSummary::serial())
}
