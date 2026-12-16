use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn gradient_output_rows_clamp_direct(
    config: EdgeConfig,
    src: &LumaRows<'_>,
    magnitude: &mut crate::EdgeFrame,
    orientation: &mut crate::LumaFrame,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<CvBackendKind> {
    let plan = gradient_kernel(config.kernel).ok_or(EidosError::IncompatibleFrames {
        reason: "gradient output requires a directional edge kernel",
    })?;
    let width = src.width();
    let height = src.len();
    let magnitude_shape = magnitude.as_frame().plane_shape(0)?;
    let orientation_shape = orientation.as_frame().plane_shape(0)?;
    if magnitude_shape.height != height
        || orientation_shape.height != height
        || magnitude_shape.row_bytes < width
        || orientation_shape.row_bytes < width
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "gradient output source and destination row shapes differ",
        });
    }

    let magnitude_mutability = magnitude.as_frame().mutability();
    let mut magnitude_write =
        magnitude
            .as_frame_mut()
            .write()
            .ok_or(EidosError::FrameNotWritable {
                mutability: magnitude_mutability,
            })?;
    let magnitude_plane = magnitude_write
        .plane(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient magnitude plane is missing",
        })?;
    let magnitude_stride = magnitude_plane.stride;
    let magnitude_data = magnitude_plane.data;

    let orientation_mutability = orientation.as_frame().mutability();
    let mut orientation_write =
        orientation
            .as_frame_mut()
            .write()
            .ok_or(EidosError::FrameNotWritable {
                mutability: orientation_mutability,
            })?;
    let orientation_plane =
        orientation_write
            .plane(0)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "gradient orientation plane is missing",
            })?;
    let orientation_stride = orientation_plane.stride;
    let orientation_data = orientation_plane.data;

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => gradient_output_direct_native_rows(
            src,
            width,
            height,
            plan,
            magnitude_data,
            magnitude_stride,
            orientation_data,
            orientation_stride,
        ),
        // Derived luma is decoded once per row into a three-row ring, so the
        // magnitude runs on the contiguous-luma vector kernels.
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            luma_ring.resize(width.saturating_mul(3), 0);
            let mut tags = [usize::MAX; 3];
            let mut backend = CvBackendKind::ScalarSpecialized;
            for y in 0..height {
                let y0 = y.saturating_sub(1);
                let y1 = y;
                let y2 = (y + 1).min(height.saturating_sub(1));
                let slot0 = ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags)?;
                let slot1 = ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags)?;
                let slot2 = ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags)?;
                let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
                let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
                let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
                let magnitude_row =
                    visible_output_row_mut(magnitude_data, magnitude_stride, width, y)?;
                let orientation_row =
                    visible_output_row_mut(orientation_data, orientation_stride, width, y)?;
                backend = write_gradient_output_direct_row(
                    a,
                    b,
                    c,
                    width,
                    plan,
                    magnitude_row,
                    orientation_row,
                );
                eidos_frame::backend_tally::note(backend, width);
            }
            Ok(backend)
        }
    }
}

pub(crate) fn gradient_output_direct_native_rows(
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    plan: GradientKernelPlan,
    magnitude_data: &mut [u8],
    magnitude_stride: usize,
    orientation_data: &mut [u8],
    orientation_stride: usize,
) -> EidosResult<CvBackendKind> {
    let mut backend = CvBackendKind::ScalarSpecialized;
    for y in 0..height {
        let rows = clamp_triplet(src, y, height)?;
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, 1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "gradient source row is shorter than visible width",
            });
        }
        let magnitude_row = visible_output_row_mut(magnitude_data, magnitude_stride, width, y)?;
        let orientation_row =
            visible_output_row_mut(orientation_data, orientation_stride, width, y)?;
        backend =
            write_gradient_output_direct_row(a, b, c, width, plan, magnitude_row, orientation_row);
        eidos_frame::backend_tally::note(backend, width);
    }
    Ok(backend)
}

/// Rayon variant of [`gradient_output_direct_native_rows`]: magnitude rows run
/// on the row executor with the tight orientation plane as their row-aligned
/// auxiliary rows. `None` when the source is not native, the scheduler would
/// stay serial, or the orientation plane is strided.
pub(crate) fn gradient_output_direct_native_rows_parallel(
    src: &LumaRows<'_>,
    plan: GradientKernelPlan,
    magnitude: &mut crate::EdgeFrame,
    orientation: &mut crate::LumaFrame,
) -> EidosResult<
    Option<(
        eidos_frame::row_execution::RowExecutionReport,
        CvBackendKind,
    )>,
> {
    let width = src.width();
    let height = src.len();
    if width == 0
        || !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
        || !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
    {
        return Ok(None);
    }
    let Some(mut orientation) = orientation
        .as_frame_mut()
        .try_as_contiguous_visible_plane_mut(0)?
    else {
        return Ok(None);
    };
    let orientation = orientation.data();
    if orientation.len() != width.saturating_mul(height) {
        return Ok(None);
    }
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_with_aux(
                magnitude.as_frame_mut(),
                0,
                orientation,
                width,
                |y, magnitude_row, orientation_row| {
                    let rows = clamp_triplet(src, y, height)?;
                    let [a, b, c] = [rows[0].data(), rows[1].data(), rows[2].data()];
                    if !rows_have_strided_width([a, b, c], width, 1) {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "gradient source row is shorter than visible width",
                        });
                    }
                    let magnitude_row = magnitude_row.get_mut(..width).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "gradient magnitude row is shorter than visible width",
                        },
                    )?;
                    let backend = write_gradient_output_direct_row(
                        a,
                        b,
                        c,
                        width,
                        plan,
                        magnitude_row,
                        orientation_row,
                    );
                    eidos_frame::backend_tally::note(backend, width);
                    Ok(())
                },
            )
        });
    Ok(Some((report?, backend)))
}

pub(crate) fn visible_output_row_mut(
    data: &mut [u8],
    stride: usize,
    width: usize,
    y: usize,
) -> EidosResult<&mut [u8]> {
    let start = y
        .checked_mul(stride)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row end overflowed",
        })?;
    data.get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "gradient output row is outside plane data",
        })
}

pub(crate) fn write_gradient_output_direct_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    width: usize,
    plan: GradientKernelPlan,
    magnitude: &mut [u8],
    orientation: &mut [u8],
) -> CvBackendKind {
    if width == 0 {
        return CvBackendKind::ScalarSpecialized;
    }
    let kernel = match gradient_clamp_kind(plan) {
        GradientClampKind::Sobel => SobelLikeKernel::Sobel,
        GradientClampKind::Prewitt => SobelLikeKernel::Prewitt,
        GradientClampKind::Scharr => SobelLikeKernel::Scharr,
        GradientClampKind::Generic => unreachable!("generic gradient output uses row dispatch"),
    };
    // Magnitude is the primary output, so its kernel sets the label; the
    // orientation row is secondary output (see `crate::backend`).
    let backend = if VECTOR_LAYER_GRADIENTS {
        gradient_clamp_row_vector(kernel, [a, b, c], width, magnitude)
    } else {
        let mode = match kernel {
            SobelLikeKernel::Sobel => Gradient3x3MagnitudeMode::Sobel,
            SobelLikeKernel::Prewitt => Gradient3x3MagnitudeMode::Prewitt,
            SobelLikeKernel::Scharr => Gradient3x3MagnitudeMode::Scharr,
        };
        gradient_3x3_magnitude_u8_clamp_row(mode, a, b, c, width, magnitude)
    };
    gradient_orientation_clamp_row_vector(kernel, [a, b, c], width, orientation);
    backend
}

#[derive(Clone, Copy)]
pub(crate) enum GradientClampKind {
    Sobel,
    Prewitt,
    Scharr,
    Generic,
}
