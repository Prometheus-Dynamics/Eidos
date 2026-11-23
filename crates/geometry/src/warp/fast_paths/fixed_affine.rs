use super::*;
use eidos_core::FrameLeaseCompat as _;

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn execute_copy_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<WarpRowExecution> {
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let width_bytes = (src.descriptor().width as usize).checked_mul(bpp).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "warp copy row width overflowed",
        },
    )?;
    let src_rows = src.visible_rows(0)?;
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Copy, |y, dst_row| {
            let src_row = src_rows
                .row(y)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "warp copy source row is outside frame data",
                })?;
            let src_data = src_row.data().get(..width_bytes).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "warp copy source row is shorter than visible width",
                }
            })?;
            let dst_data = dst_row.get_mut(..width_bytes).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "warp copy destination row is shorter than visible width",
                }
            })?;
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if crate::warp::rvv::copy(src_data, dst_data) {
                return Ok(());
            }
            dst_data.copy_from_slice(src_data);
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

pub(crate) fn execute_affine_nearest_fixed_point_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::AffineTransform,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp == 0 || bpp > 4 {
        return Ok(None);
    }
    execute_fixed_affine_nearest_rows(src, dst, None, fixed, bpp).map(Some)
}

pub(crate) fn execute_affine_nearest_fixed_point_clamp_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::AffineTransform,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp == 0 || bpp > 4 {
        return Ok(None);
    }
    let window = validate_affine_window(dst, window)?;
    execute_fixed_affine_nearest_rows(src, dst, Some(window), fixed, bpp).map(Some)
}

pub(crate) fn execute_affine_linear_fixed_point_clamp_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::AffineTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    if first_plane_bytes_per_pixel(validate_readable(src)?.format_class())? != 1 {
        return Ok(None);
    }
    execute_fixed_affine_linear_rows(src, dst, None, fixed, 1, math).map(Some)
}

pub(crate) fn execute_affine_linear_fixed_point_clamp_luma_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::AffineTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    if first_plane_bytes_per_pixel(validate_readable(src)?.format_class())? != 1 {
        return Ok(None);
    }
    let window = validate_affine_window(dst, window)?;
    execute_fixed_affine_linear_rows(src, dst, Some(window), fixed, 1, math).map(Some)
}

pub(crate) fn execute_affine_linear_fixed_point_clamp_packed_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::AffineTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp <= 1 || bpp > 4 {
        return Ok(None);
    }
    execute_fixed_affine_linear_rows(src, dst, None, fixed, bpp, math).map(Some)
}

pub(crate) fn execute_affine_linear_fixed_point_clamp_packed_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::AffineTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedAffine2d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp <= 1 || bpp > 4 {
        return Ok(None);
    }
    let window = validate_affine_window(dst, window)?;
    execute_fixed_affine_linear_rows(src, dst, Some(window), fixed, bpp, math).map(Some)
}

fn execute_fixed_affine_linear_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedAffine2d,
    bpp: usize,
    math: LinearMath,
) -> EidosResult<WarpRowExecution> {
    match bpp {
        1 => execute_fixed_affine_linear_rows_bpp::<1>(src, dst, window, fixed, math),
        3 => execute_fixed_affine_linear_rows_bpp::<3>(src, dst, window, fixed, math),
        4 => execute_fixed_affine_linear_rows_bpp::<4>(src, dst, window, fixed, math),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine linear warp supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

fn execute_fixed_affine_linear_rows_bpp<const BPP: usize>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedAffine2d,
    math: LinearMath,
) -> EidosResult<WarpRowExecution> {
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let x_start = window.map_or(0, |window| window.x as usize);
    let x_end = window.map_or(dst_width, |window| window.right() as usize);
    let y_start = window.map_or(0, |window| window.y as usize);
    let y_end = window.map_or(dst.descriptor().height as usize, |window| {
        window.bottom() as usize
    });
    let planes = src.planes();
    let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let source = ValidatedLinearClampSource::new::<BPP>(plane, src_width, src_height)?;
    let byte_start = x_start
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine warp destination byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine warp destination byte offset overflowed",
        })?;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    let x_start_fixed = x_start as i64;
                    let dy_fixed = dy as i64;
                    let mut x_fixed = fixed
                        .m00
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m01.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m02);
                    let mut y_fixed = fixed
                        .m10
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m11.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m12);
                    let dst_pixels =
            dst_row
                .get_mut(byte_start..byte_end)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "fixed-point affine warp destination row is shorter than visible width",
                })?;
                    let lanes =
                        AffineRowPoints::new(dst_pixels.len() / BPP, x_fixed, y_fixed, fixed)
                            .and_then(|points| {
                                source.write_generated_row::<BPP, _>(math, points, dst_pixels)
                            });
                    let backend = match lanes {
                        Some(backend) => backend,
                        None => source.write_row::<BPP, true>(math, dst_pixels, || {
                            let point = fixed_affine_point(x_fixed, y_fixed);
                            x_fixed = x_fixed.saturating_add(fixed.m00);
                            y_fixed = y_fixed.saturating_add(fixed.m10);
                            point
                        })?,
                    };
                    eidos_frame::backend_tally::note(backend, dst_pixels.len() / BPP);
                    Ok(())
                },
            )
        });
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

fn execute_fixed_affine_nearest_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedAffine2d,
    bpp: usize,
) -> EidosResult<WarpRowExecution> {
    match bpp {
        1 => execute_fixed_affine_nearest_rows_bpp::<1>(src, dst, window, fixed),
        3 => execute_fixed_affine_nearest_rows_bpp::<3>(src, dst, window, fixed),
        4 => execute_fixed_affine_nearest_rows_bpp::<4>(src, dst, window, fixed),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine nearest warp supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

fn execute_fixed_affine_nearest_rows_bpp<const BPP: usize>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedAffine2d,
) -> EidosResult<WarpRowExecution> {
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let x_start = window.map_or(0, |window| window.x as usize);
    let x_end = window.map_or(dst_width, |window| window.right() as usize);
    let y_start = window.map_or(0, |window| window.y as usize);
    let y_end = window.map_or(dst.descriptor().height as usize, |window| {
        window.bottom() as usize
    });
    let planes = src.planes();
    let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let source = ValidatedNearestClampSource::new::<BPP>(plane, src_width, src_height)?;
    let byte_start = x_start
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine warp destination byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point affine warp destination byte offset overflowed",
        })?;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    let x_start_fixed = x_start as i64;
                    let dy_fixed = dy as i64;
                    let mut x_fixed = fixed
                        .m00
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m01.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m02);
                    let mut y_fixed = fixed
                        .m10
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m11.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m12);
                    let dst_pixels =
            dst_row
                .get_mut(byte_start..byte_end)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "fixed-point affine warp destination row is shorter than visible width",
                })?;
                    let pixels = dst_pixels.len() / BPP;
                    if let Some(backend) = AffineRowPoints::nearest(pixels, x_fixed, y_fixed, fixed)
                        .and_then(|points| source.write_lane_row::<BPP, _>(points, dst_pixels))
                    {
                        eidos_frame::backend_tally::note(backend, pixels);
                        return Ok(());
                    }
                    let mut sampler = source.row_sampler::<BPP>();
                    for dst_pixel in dst_pixels.chunks_exact_mut(BPP) {
                        sampler.write_integer(
                            fixed_round_to_i32(x_fixed),
                            fixed_round_to_i32(y_fixed),
                            dst_pixel,
                        );
                        x_fixed = x_fixed.saturating_add(fixed.m00);
                        y_fixed = y_fixed.saturating_add(fixed.m10);
                    }
                    Ok(())
                },
            )
        });
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

fn validate_affine_window(dst: &eidos_core::FrameLease, window: RectI) -> EidosResult<RectI> {
    validate_dst_window(
        window,
        dst.descriptor().width as usize,
        dst.descriptor().height as usize,
    )
}
