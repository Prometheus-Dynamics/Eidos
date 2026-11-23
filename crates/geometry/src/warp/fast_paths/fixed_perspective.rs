use super::*;
use eidos_core::FrameLeaseCompat as _;

pub(crate) fn execute_perspective_nearest_fixed_point_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp == 0 || bpp > 4 {
        return Ok(None);
    }
    execute_fixed_perspective_nearest_rows(src, dst, None, fixed, bpp).map(Some)
}

pub(crate) fn execute_perspective_nearest_fixed_point_clamp_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp == 0 || bpp > 4 {
        return Ok(None);
    }
    let window = validate_perspective_window(dst, window)?;
    execute_fixed_perspective_nearest_rows(src, dst, Some(window), fixed, bpp).map(Some)
}

pub(crate) fn execute_perspective_linear_fixed_point_clamp_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    if first_plane_bytes_per_pixel(validate_readable(src)?.format_class())? != 1 {
        return Ok(None);
    }
    execute_fixed_perspective_linear_rows(src, dst, None, fixed, 1, math).map(Some)
}

pub(crate) fn execute_perspective_linear_fixed_point_clamp_luma_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    if first_plane_bytes_per_pixel(validate_readable(src)?.format_class())? != 1 {
        return Ok(None);
    }
    let window = validate_perspective_window(dst, window)?;
    execute_fixed_perspective_linear_rows(src, dst, Some(window), fixed, 1, math).map(Some)
}

pub(crate) fn execute_perspective_linear_fixed_point_clamp_packed_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    transform: crate::PerspectiveTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp <= 1 || bpp > 4 {
        return Ok(None);
    }
    execute_fixed_perspective_linear_rows(src, dst, None, fixed, bpp, math).map(Some)
}

pub(crate) fn execute_perspective_linear_fixed_point_clamp_packed_first_plane_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    transform: crate::PerspectiveTransform,
    math: LinearMath,
) -> EidosResult<Option<WarpRowExecution>> {
    let Some(fixed) = FixedPerspective3d::from_transform(transform) else {
        return Ok(None);
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    if bpp <= 1 || bpp > 4 {
        return Ok(None);
    }
    let window = validate_perspective_window(dst, window)?;
    execute_fixed_perspective_linear_rows(src, dst, Some(window), fixed, bpp, math).map(Some)
}

fn execute_fixed_perspective_linear_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedPerspective3d,
    bpp: usize,
    math: LinearMath,
) -> EidosResult<WarpRowExecution> {
    match bpp {
        1 => execute_fixed_perspective_linear_rows_bpp::<1>(src, dst, window, fixed, math),
        3 => execute_fixed_perspective_linear_rows_bpp::<3>(src, dst, window, fixed, math),
        4 => execute_fixed_perspective_linear_rows_bpp::<4>(src, dst, window, fixed, math),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point perspective linear warp supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

fn execute_fixed_perspective_linear_rows_bpp<const BPP: usize>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedPerspective3d,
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
            reason: "fixed-point perspective warp destination byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point perspective warp destination byte offset overflowed",
        })?;
    let (rows, backend) = eidos_frame::backend_tally::tally(
        CvBackendKind::ScalarSpecialized,
        || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    let x_start_fixed = x_start as i64;
                    let dy_fixed = dy as i64;
                    let mut x_num = fixed
                        .m00
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m01.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m02);
                    let mut y_num = fixed
                        .m10
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m11.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m12);
                    let mut w_den = fixed
                        .m20
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m21.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m22);
                    let dst_pixels = dst_row.get_mut(byte_start..byte_end).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "fixed-point perspective warp destination row is shorter than visible width",
                },
            )?;
                    let lanes = PerspectiveRowPoints::new(
                        dst_pixels.len() / BPP,
                        x_num,
                        y_num,
                        w_den,
                        fixed,
                    )
                    .and_then(|points| {
                        source.write_generated_row::<BPP, _>(math, points, dst_pixels)
                    });
                    let backend = match lanes {
                        Some(backend) => backend,
                        None => source.write_row::<BPP, false>(math, dst_pixels, || {
                            let point = fixed_perspective_point(x_num, y_num, w_den);
                            x_num = x_num.saturating_add(fixed.m00);
                            y_num = y_num.saturating_add(fixed.m10);
                            w_den = w_den.saturating_add(fixed.m20);
                            point
                        })?,
                    };
                    eidos_frame::backend_tally::note(backend, dst_pixels.len() / BPP);
                    Ok(())
                },
            )
        },
    );
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

fn execute_fixed_perspective_nearest_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedPerspective3d,
    bpp: usize,
) -> EidosResult<WarpRowExecution> {
    match bpp {
        1 => execute_fixed_perspective_nearest_rows_bpp::<1>(src, dst, window, fixed),
        3 => execute_fixed_perspective_nearest_rows_bpp::<3>(src, dst, window, fixed),
        4 => execute_fixed_perspective_nearest_rows_bpp::<4>(src, dst, window, fixed),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point perspective nearest warp supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

fn execute_fixed_perspective_nearest_rows_bpp<const BPP: usize>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: Option<RectI>,
    fixed: FixedPerspective3d,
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
            reason: "fixed-point perspective warp destination byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point perspective warp destination byte offset overflowed",
        })?;
    let (rows, backend) = eidos_frame::backend_tally::tally(
        CvBackendKind::ScalarSpecialized,
        || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    let x_start_fixed = x_start as i64;
                    let dy_fixed = dy as i64;
                    let mut x_num = fixed
                        .m00
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m01.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m02);
                    let mut y_num = fixed
                        .m10
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m11.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m12);
                    let mut w_den = fixed
                        .m20
                        .saturating_mul(x_start_fixed)
                        .saturating_add(fixed.m21.saturating_mul(dy_fixed))
                        .saturating_add(fixed.m22);
                    let dst_pixels = dst_row.get_mut(byte_start..byte_end).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "fixed-point perspective warp destination row is shorter than visible width",
                },
            )?;
                    let pixels = dst_pixels.len() / BPP;
                    if let Some(backend) =
                        PerspectiveRowPoints::new(pixels, x_num, y_num, w_den, fixed)
                            .and_then(|points| source.write_lane_row::<BPP, _>(points, dst_pixels))
                    {
                        eidos_frame::backend_tally::note(backend, pixels);
                        return Ok(());
                    }
                    let mut sampler = source.row_sampler::<BPP>();
                    for dst_pixel in dst_pixels.chunks_exact_mut(BPP) {
                        sampler
                            .write_point(fixed_perspective_point(x_num, y_num, w_den), dst_pixel)?;
                        x_num = x_num.saturating_add(fixed.m00);
                        y_num = y_num.saturating_add(fixed.m10);
                        w_den = w_den.saturating_add(fixed.m20);
                    }
                    Ok(())
                },
            )
        },
    );
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

fn validate_perspective_window(dst: &eidos_core::FrameLease, window: RectI) -> EidosResult<RectI> {
    validate_dst_window(
        window,
        dst.descriptor().width as usize,
        dst.descriptor().height as usize,
    )
}
