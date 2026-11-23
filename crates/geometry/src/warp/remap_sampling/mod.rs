pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn validate_warp_frames(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    validate_compatible_format(src, dst)?;
    validate_no_alias_if_required(src, dst)?;
    let readable = validate_readable(src)?;
    validate_writable(dst)?;
    match readable.format_class() {
        FrameFormatClass::Luma8 | FrameFormatClass::PackedColor(_) => Ok(()),
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: src.descriptor().fourcc,
        }),
    }
}

pub(crate) fn execute_nearest_clamp_dense_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    map: &[PointF],
) -> EidosResult<WarpRowExecution> {
    execute_nearest_clamp_dense_full(src, dst, map, |point| *point, point_coordinates)
}

/// The interleaved coordinates of a map row of float points.
fn point_coordinates(points: &[PointF]) -> Option<&[f32]> {
    Some(PointF::interleaved(points))
}

/// Map rows of fixed-point points have no float coordinates to read.
fn no_coordinates<T>(_: &[T]) -> Option<&[f32]> {
    None
}

pub(crate) fn execute_nearest_clamp_dense_fixed_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    map: &[(i32, i32)],
    scale_bits: u8,
) -> EidosResult<WarpRowExecution> {
    let scale = (1u32 << scale_bits) as f32;
    execute_nearest_clamp_dense_full(
        src,
        dst,
        map,
        move |point| PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        },
        no_coordinates,
    )
}

pub(crate) fn execute_nearest_clamp_dense_compact_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    map: &[(i16, i16)],
    scale_bits: u8,
) -> EidosResult<WarpRowExecution> {
    let scale = (1u32 << scale_bits) as f32;
    execute_nearest_clamp_dense_full(
        src,
        dst,
        map,
        move |point| PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        },
        no_coordinates,
    )
}

fn execute_nearest_clamp_dense_full<T, F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    map: &[T],
    point: F,
    coordinates: fn(&[T]) -> Option<&[f32]>,
) -> EidosResult<WarpRowExecution>
where
    T: Sync,
    F: Fn(&T) -> PointF + Copy + Sync,
{
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let expected = dst_width
        .checked_mul(dst_height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "remap destination dimensions overflowed",
        })?;
    if map.len() != expected {
        return Err(EidosError::IncompatibleFrames {
            reason: "remap map point count must match destination dimensions",
        });
    }
    execute_nearest_clamp_dense_rows_layout(
        src,
        dst,
        0,
        dst_width,
        0,
        dst_height,
        map,
        dst_width,
        0,
        0,
        point,
        coordinates,
    )
}

/// Executes a prevalidated destination window against a dense point grid.
///
/// `map_origin_*` identifies the destination coordinate represented by map
/// element `(0, 0)`: raw window maps use the window origin, while prepared
/// full-frame plans use `(0, 0)`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_nearest_clamp_dense_rows_validated_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    map: &[PointF],
    map_width: usize,
    map_origin_x: usize,
    map_origin_y: usize,
) -> EidosResult<WarpRowExecution> {
    execute_nearest_clamp_dense_rows_layout(
        src,
        dst,
        window.x as usize,
        window.right() as usize,
        window.y as usize,
        window.bottom() as usize,
        map,
        map_width,
        map_origin_x,
        map_origin_y,
        |point| *point,
        point_coordinates,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_nearest_clamp_dense_fixed_rows_validated_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    map: &[(i32, i32)],
    scale_bits: u8,
    map_width: usize,
    map_origin_x: usize,
    map_origin_y: usize,
) -> EidosResult<WarpRowExecution> {
    let scale = (1u32 << scale_bits) as f32;
    execute_nearest_clamp_dense_rows_layout(
        src,
        dst,
        window.x as usize,
        window.right() as usize,
        window.y as usize,
        window.bottom() as usize,
        map,
        map_width,
        map_origin_x,
        map_origin_y,
        move |point| PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        },
        no_coordinates,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_nearest_clamp_dense_compact_rows_validated_window(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    map: &[(i16, i16)],
    scale_bits: u8,
    map_width: usize,
    map_origin_x: usize,
    map_origin_y: usize,
) -> EidosResult<WarpRowExecution> {
    let scale = (1u32 << scale_bits) as f32;
    execute_nearest_clamp_dense_rows_layout(
        src,
        dst,
        window.x as usize,
        window.right() as usize,
        window.y as usize,
        window.bottom() as usize,
        map,
        map_width,
        map_origin_x,
        map_origin_y,
        move |point| PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        },
        no_coordinates,
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_nearest_clamp_dense_rows_layout<T, F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    map: &[T],
    map_width: usize,
    map_origin_x: usize,
    map_origin_y: usize,
    point: F,
    coordinates: fn(&[T]) -> Option<&[f32]>,
) -> EidosResult<WarpRowExecution>
where
    T: Sync,
    F: Fn(&T) -> PointF + Copy + Sync,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let map_x = x_start
        .checked_sub(map_origin_x)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap window starts before map origin",
        })?;
    let map_y = y_start
        .checked_sub(map_origin_y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap window starts before map origin",
        })?;
    let pixel_count = x_end
        .checked_sub(x_start)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap window has an invalid horizontal extent",
        })?;
    let row_count = y_end
        .checked_sub(y_start)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap window has an invalid vertical extent",
        })?;
    let map_x_end = map_x
        .checked_add(pixel_count)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap map row extent overflowed",
        })?;
    if map_width == 0 || row_count == 0 || map_x_end > map_width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap map row is outside map data",
        });
    }
    let last_map_row = map_y
        .checked_add(row_count - 1)
        .and_then(|row| row.checked_mul(map_width))
        .and_then(|start| start.checked_add(map_x_end))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "dense remap map byte extent overflowed",
        })?;
    if last_map_row > map.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap map row is outside map data",
        });
    }

    match bpp {
        1 => execute_nearest_clamp_dense_rows_bpp::<1, _, _>(
            src,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            map_width,
            map_x,
            map_y,
            point,
            coordinates,
        ),
        3 => execute_nearest_clamp_dense_rows_bpp::<3, _, _>(
            src,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            map_width,
            map_x,
            map_y,
            point,
            coordinates,
        ),
        4 => execute_nearest_clamp_dense_rows_bpp::<4, _, _>(
            src,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            map_width,
            map_x,
            map_y,
            point,
            coordinates,
        ),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "nearest Clamp sampling supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

#[allow(clippy::too_many_arguments)]
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn execute_nearest_clamp_dense_rows_bpp<const BPP: usize, T, F>(
    src: &eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    map: &[T],
    map_width: usize,
    map_x: usize,
    map_y: usize,
    point: F,
    coordinates: fn(&[T]) -> Option<&[f32]>,
) -> EidosResult<WarpRowExecution>
where
    T: Sync,
    F: Fn(&T) -> PointF + Copy + Sync,
{
    let planes = src.planes();
    let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let source = ValidatedNearestClampSource::new::<BPP>(plane, src_width, src_height)?;
    let byte_start = x_start
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let point_count = x_end - x_start;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    let local_y = map_y + (dy - y_start);
                    let point_start = local_y * map_width + map_x;
                    let point_end = point_start + point_count;
                    let points = map.get(point_start..point_end).ok_or_else(|| {
                        EidosError::InvalidFrameDescriptor {
                            reason: "dense remap map row is outside map data",
                        }
                    })?;
                    let dst_pixels = dst_row.get_mut(byte_start..byte_end).ok_or_else(|| {
                        EidosError::InvalidFrameDescriptor {
                            reason: "warp destination pixel is outside row data",
                        }
                    })?;
                    let backend = source.write_dense_row::<BPP, T>(
                        points,
                        point,
                        coordinates(points),
                        dst_pixels,
                    )?;
                    eidos_frame::backend_tally::note(backend, point_count);
                    Ok(())
                },
            )
        });
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

pub(crate) fn execute_remap_rows<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    interpolation: Interpolation,
    border: BorderMode,
    map: F,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let src_rows = src.visible_rows(0)?;
    match interpolation {
        Interpolation::Nearest => execute_nearest_remap_rows(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            0,
            dst_width,
            0,
            dst_height,
            bpp,
            border,
            &map,
        ),
        Interpolation::Linear => execute_linear_remap_rows(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            dst_width,
            bpp,
            border,
            &map,
            LinearMath::Float,
        ),
        Interpolation::LinearFixedPoint => execute_linear_remap_rows(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            dst_width,
            bpp,
            border,
            &map,
            LinearMath::FixedPoint,
        ),
        Interpolation::Cubic | Interpolation::Lanczos3 => execute_kernel_remap_rows(
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            0,
            dst_width,
            0,
            dst_height,
            bpp,
            border,
            &map,
            kernel_of(interpolation)?,
        ),
        Interpolation::Area => Err(UNSUPPORTED_WARP_INTERPOLATION),
    }
}

const UNSUPPORTED_WARP_INTERPOLATION: EidosError = EidosError::IncompatibleFrames {
    reason: "warp/remap supports nearest, linear, cubic and Lanczos3 interpolation",
};

fn kernel_of(interpolation: Interpolation) -> EidosResult<crate::interp_weights::SeparableKernel> {
    crate::interp_weights::SeparableKernel::from_interpolation(interpolation)
        .ok_or(UNSUPPORTED_WARP_INTERPOLATION)
}

/// [`execute_remap_rows`] over a dense full-frame map, whose rows bilinear
/// Clamp sampling reads directly instead of point by point.
pub(crate) fn execute_remap_dense_rows(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    interpolation: Interpolation,
    border: BorderMode,
    map: &[PointF],
) -> EidosResult<WarpRowExecution> {
    let dst_width = dst.descriptor().width as usize;
    let at = |x: usize, y: usize| map[y * dst_width + x];
    let math = match interpolation {
        Interpolation::Linear if border == BorderMode::Clamp => LinearMath::Float,
        Interpolation::LinearFixedPoint if border == BorderMode::Clamp => LinearMath::FixedPoint,
        _ => return execute_remap_rows(src, dst, interpolation, border, at),
    };
    let bpp = first_plane_bytes_per_pixel(validate_readable(src)?.format_class())?;
    let (src_width, src_height) = (
        src.descriptor().width as usize,
        src.descriptor().height as usize,
    );
    let dst_height = dst.descriptor().height as usize;
    let src_rows = src.visible_rows(0)?;
    execute_linear_clamp_remap_rows(
        src,
        src_rows.slice(),
        src_width,
        src_height,
        dst,
        0,
        dst_width,
        0,
        dst_height,
        bpp,
        &at,
        math == LinearMath::Float,
        Some((map, dst_width)),
        math,
    )
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn execute_linear_remap_rows<F>(
    src: &eidos_core::FrameLease,
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    dst_width: usize,
    bpp: usize,
    border: BorderMode,
    map: &F,
    math: LinearMath,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if border == BorderMode::Clamp {
        let dst_height = dst.descriptor().height as usize;
        return execute_linear_clamp_remap_rows(
            src,
            src_rows,
            src_width,
            src_height,
            dst,
            0,
            dst_width,
            0,
            dst_height,
            bpp,
            map,
            math == LinearMath::Float,
            None,
            math,
        );
    }
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if math == LinearMath::Float
                && crate::warp::rvv::linear_row(
                    src_rows,
                    (src_width, src_height, bpp),
                    border,
                    map,
                    (dy, 0, dst_width),
                    dst_row,
                )?
            {
                return Ok(());
            }
            for dx in 0..dst_width {
                let point = map(dx, dy);
                let sample =
                    sample_linear_math(src_rows, src_width, src_height, bpp, border, point, math)?;
                let dst_start = dx * bpp;
                let Some(dst_pixel) = dst_row.get_mut(dst_start..dst_start + bpp) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "warp destination pixel is outside row data",
                    });
                };
                dst_pixel.copy_from_slice(&sample[..bpp]);
            }
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

pub(crate) fn execute_remap_rows_validated_window<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    interpolation: Interpolation,
    border: BorderMode,
    map: F,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let src_rows = src.visible_rows(0)?;
    match interpolation {
        Interpolation::Nearest => execute_nearest_remap_rows(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            window.x as usize,
            window.right() as usize,
            window.y as usize,
            window.bottom() as usize,
            bpp,
            border,
            &map,
        ),
        Interpolation::Linear => execute_linear_remap_rows_window(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            window,
            bpp,
            border,
            &map,
            LinearMath::Float,
        ),
        Interpolation::LinearFixedPoint => execute_linear_remap_rows_window(
            src,
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            window,
            bpp,
            border,
            &map,
            LinearMath::FixedPoint,
        ),
        Interpolation::Cubic | Interpolation::Lanczos3 => execute_kernel_remap_rows(
            src_rows.slice(),
            src_width,
            src_height,
            dst,
            window.x as usize,
            window.right() as usize,
            window.y as usize,
            window.bottom() as usize,
            bpp,
            border,
            &map,
            kernel_of(interpolation)?,
        ),
        Interpolation::Area => Err(UNSUPPORTED_WARP_INTERPOLATION),
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn execute_linear_remap_rows_window<F>(
    src: &eidos_core::FrameLease,
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    bpp: usize,
    border: BorderMode,
    map: &F,
    math: LinearMath,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if border == BorderMode::Clamp {
        return execute_linear_clamp_remap_rows(
            src,
            src_rows,
            src_width,
            src_height,
            dst,
            window.x as usize,
            window.right() as usize,
            window.y as usize,
            window.bottom() as usize,
            bpp,
            map,
            false,
            None,
            math,
        );
    }
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            if dy < window.y as usize || dy >= window.bottom() as usize {
                return Ok(());
            }
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if math == LinearMath::Float
                && crate::warp::rvv::linear_row(
                    src_rows,
                    (src_width, src_height, bpp),
                    border,
                    map,
                    (dy, window.x as usize, window.right() as usize),
                    dst_row,
                )?
            {
                return Ok(());
            }
            for dx in window.x as usize..window.right() as usize {
                let point = map(dx, dy);
                let sample =
                    sample_linear_math(src_rows, src_width, src_height, bpp, border, point, math)?;
                let dst_start = dx * bpp;
                let Some(dst_pixel) = dst_row.get_mut(dst_start..dst_start + bpp) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "warp destination pixel is outside row data",
                    });
                };
                dst_pixel.copy_from_slice(&sample[..bpp]);
            }
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

#[allow(clippy::too_many_arguments)]
fn execute_linear_clamp_remap_rows<F>(
    src: &eidos_core::FrameLease,
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    bpp: usize,
    map: &F,
    try_translation: bool,
    dense: Option<(&[PointF], usize)>,
    math: LinearMath,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    match bpp {
        1 => execute_linear_clamp_remap_rows_bpp::<1, F>(
            src,
            src_rows,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            try_translation,
            dense,
            math,
        ),
        3 => execute_linear_clamp_remap_rows_bpp::<3, F>(
            src,
            src_rows,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            try_translation,
            dense,
            math,
        ),
        4 => execute_linear_clamp_remap_rows_bpp::<4, F>(
            src,
            src_rows,
            src_width,
            src_height,
            dst,
            x_start,
            x_end,
            y_start,
            y_end,
            map,
            try_translation,
            dense,
            math,
        ),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "linear Clamp sampling supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_linear_clamp_remap_rows_bpp<const BPP: usize, F>(
    src: &eidos_core::FrameLease,
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    map: &F,
    try_translation: bool,
    dense: Option<(&[PointF], usize)>,
    math: LinearMath,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    let planes = src.planes();
    let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let source = ValidatedLinearClampSource::new::<BPP>(plane, src_width, src_height)?;
    let byte_start = x_start
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let pixels = x_end - x_start;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    if dy < y_start || dy >= y_end {
                        return Ok(());
                    }
                    // Packed translation rows keep to the lanes where they
                    // take every row: the scalar translation fill for packed
                    // pixels has no vector kernel.
                    if try_translation && (BPP == 1 || !source.packed_rows_on_lanes()) {
                        let selected = match BPP {
                            1 => try_fill_linear_luma_translation_remap_row(
                                src_rows, src_width, src_height, x_end, dy, dst_row, map,
                            )?,
                            3 => try_fill_linear_packed3_translation_remap_row(
                                src_rows, src_width, src_height, x_end, dy, dst_row, map,
                            )?,
                            4 => try_fill_linear_packed4_translation_remap_row(
                                src_rows, src_width, src_height, x_end, dy, dst_row, map,
                            )?,
                            _ => unreachable!("BPP is validated before row execution"),
                        };
                        if let Some(row_backend) = selected {
                            eidos_frame::backend_tally::note(row_backend, pixels);
                            return Ok(());
                        }
                    }
                    let dst_pixels = dst_row.get_mut(byte_start..byte_end).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "warp destination pixel is outside row data",
                        },
                    )?;
                    let row_backend = if let Some((points, map_width)) = dense {
                        let start = (dy - y_start) * map_width;
                        let row = points.get(start..start + (x_end - x_start)).ok_or(
                            EidosError::InvalidFrameDescriptor {
                                reason: "dense remap map row is outside map data",
                            },
                        )?;
                        source.write_row::<BPP, true>(math, dst_pixels, MapRowPoints(row.iter()))?
                    } else {
                        let mut x = x_start;
                        source.write_row::<BPP, true>(math, dst_pixels, || {
                            x += 1;
                            map(x - 1, dy)
                        })?
                    };
                    eidos_frame::backend_tally::note(row_backend, pixels);
                    Ok(())
                },
            )
        });
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn execute_nearest_remap_rows<F>(
    src: &eidos_core::FrameLease,
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    bpp: usize,
    border: BorderMode,
    map: &F,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if border == BorderMode::Clamp {
        return execute_nearest_clamp_remap_rows(
            src, src_width, src_height, dst, x_start, x_end, y_start, y_end, bpp, map,
        );
    }
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            if dy < y_start || dy >= y_end {
                return Ok(());
            }
            for dx in x_start..x_end {
                let point = map(dx, dy);
                let sample = sample_nearest(src_rows, src_width, src_height, bpp, border, point)?;
                let dst_start = dx * bpp;
                let Some(dst_pixel) = dst_row.get_mut(dst_start..dst_start + bpp) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "warp destination pixel is outside row data",
                    });
                };
                dst_pixel.copy_from_slice(&sample[..bpp]);
            }
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

#[allow(clippy::too_many_arguments)]
fn execute_nearest_clamp_remap_rows<F>(
    src: &eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    bpp: usize,
    map: &F,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    match bpp {
        1 => execute_nearest_clamp_remap_rows_bpp::<1, F>(
            src, src_width, src_height, dst, x_start, x_end, y_start, y_end, map,
        ),
        3 => execute_nearest_clamp_remap_rows_bpp::<3, F>(
            src, src_width, src_height, dst, x_start, x_end, y_start, y_end, map,
        ),
        4 => execute_nearest_clamp_remap_rows_bpp::<4, F>(
            src, src_width, src_height, dst, x_start, x_end, y_start, y_end, map,
        ),
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "nearest Clamp sampling supports luma, RGB/BGR, and RGBA/BGRA rows",
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_nearest_clamp_remap_rows_bpp<const BPP: usize, F>(
    src: &eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    map: &F,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    let planes = src.planes();
    let plane = planes.first().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let source = ValidatedNearestClampSource::new::<BPP>(plane, src_width, src_height)?;
    let byte_start = x_start
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let byte_end = x_end
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp destination pixel byte offset overflowed",
        })?;
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            if dy < y_start || dy >= y_end {
                return Ok(());
            }
            let dst_pixels = dst_row.get_mut(byte_start..byte_end).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "warp destination pixel is outside row data",
                },
            )?;
            let mut sampler = source.row_sampler::<BPP>();
            for (offset, dst_pixel) in dst_pixels.chunks_exact_mut(BPP).enumerate() {
                sampler.write_point(map(x_start + offset, dy), dst_pixel)?;
            }
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

pub(crate) fn validate_dst_window(
    window: RectI,
    dst_width: usize,
    dst_height: usize,
) -> EidosResult<RectI> {
    if window.x < 0
        || window.y < 0
        || window.width == 0
        || window.height == 0
        || window.right() as usize > dst_width
        || window.bottom() as usize > dst_height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp destination window is outside destination bounds",
        });
    }
    Ok(window)
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn try_fill_linear_luma_translation_remap_row<F>(
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &F,
) -> EidosResult<Option<CvBackendKind>>
where
    F: Fn(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok((dst_width == 0).then_some(CvBackendKind::ScalarSpecialized));
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(None);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows
        .row(y0)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "warp source row is outside frame data",
        })?;
    let row1 = src_rows
        .row(y1)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "warp source row is outside frame data",
        })?;
    let Some(row0) = row0.data().get(..src_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    Ok(Some(fill_linear_translation_row(
        row0, row1, dst, src_width, 1, tx, wy,
    )))
}

fn try_fill_linear_packed4_translation_remap_row<F>(
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &F,
) -> EidosResult<Option<CvBackendKind>>
where
    F: Fn(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok((dst_width == 0).then_some(CvBackendKind::ScalarSpecialized));
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(None);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let src_len = src_width.saturating_mul(4);
    let dst_len = dst_width.saturating_mul(4);
    let Some(row0) = row0.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    Ok(Some(fill_linear_translation_row(
        row0, row1, dst, src_width, 4, tx, wy,
    )))
}

fn try_fill_linear_packed3_translation_remap_row<F>(
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &F,
) -> EidosResult<Option<CvBackendKind>>
where
    F: Fn(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok((dst_width == 0).then_some(CvBackendKind::ScalarSpecialized));
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(None);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let src_len = src_width.saturating_mul(3);
    let dst_len = dst_width.saturating_mul(3);
    let Some(row0) = row0.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    Ok(Some(fill_linear_translation_row(
        row0, row1, dst, src_width, 3, tx, wy,
    )))
}

#[inline(always)]
fn clamp_i32_to_index(value: i32, len: usize) -> usize {
    if value <= 0 {
        0
    } else {
        (value as usize).min(len - 1)
    }
}

pub(crate) fn sample_nearest(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        point.x.round() as i32,
        point.y.round() as i32,
    )
}

pub(crate) fn sample_linear(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    let x0 = point.x.floor();
    let y0 = point.y.floor();
    let wx = point.x - x0;
    let wy = point.y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let p00 = sample_integer(rows, width, height, bpp, border, x0, y0)?;
    let p10 = sample_integer(rows, width, height, bpp, border, x0.saturating_add(1), y0)?;
    let p01 = sample_integer(rows, width, height, bpp, border, x0, y0.saturating_add(1))?;
    let p11 = sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        x0.saturating_add(1),
        y0.saturating_add(1),
    )?;
    let mut out = [0u8; 4];
    for channel in 0..bpp {
        let top = (p00[channel] as f32).mul_add(1.0 - wx, p10[channel] as f32 * wx);
        let bottom = (p01[channel] as f32).mul_add(1.0 - wx, p11[channel] as f32 * wx);
        out[channel] = top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8;
    }
    Ok(out)
}

/// [`sample_linear`] or [`sample_linear_fixed`], per `math`.
#[allow(clippy::too_many_arguments)]
fn sample_linear_math(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
    math: LinearMath,
) -> EidosResult<[u8; 4]> {
    match math {
        LinearMath::Float => sample_linear(rows, width, height, bpp, border, point),
        LinearMath::FixedPoint => sample_linear_fixed(rows, width, height, bpp, border, point),
    }
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn sample_integer(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    x: i32,
    y: i32,
) -> EidosResult<[u8; 4]> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return constant_or_invalid(border);
    };
    let row = rows
        .row(y)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "warp source row is outside frame data",
        })?;
    let start = x
        .checked_mul(bpp)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "warp source pixel byte offset overflowed",
        })?;
    let pixel =
        row.data()
            .get(start..start + bpp)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "warp source pixel is outside row data",
            })?;
    let mut out = [0u8; 4];
    out[..bpp].copy_from_slice(pixel);
    Ok(out)
}

pub(crate) fn constant_or_invalid(border: BorderMode) -> EidosResult<[u8; 4]> {
    match border {
        BorderMode::Constant(value) => Ok([value; 4]),
        BorderMode::Transparent => Ok([0; 4]),
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            })
        }
    }
}
