use super::*;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::LumaSourceKind;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod patch_rows;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod vector;

pub fn sample_luma(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<u8> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return match border {
            BorderMode::Constant(value) => Ok(value),
            BorderMode::Transparent => Ok(0),
            BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
                reason: "sample skipped by border policy",
            }),
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => Err(EidosError::InvalidFrameDescriptor {
                reason: "source frame has no sampleable pixels",
            }),
        };
    };
    src.row(y)?.value(x)
}

/// Points per lane span: enough to amortize dispatch, small enough for the
/// stack.
const POINT_SPAN: usize = 256;

/// Writes the Clamp bilinear sample of `src` at each point `next` yields
/// into `dst`, exactly as [`sample_luma_bilinear`], and returns the backend
/// that wrote most of them. A tight native luma plane samples spans of
/// points on the vector lanes; other sources, and spans holding a
/// non-finite or huge coordinate, sample point by point, which reports the
/// non-finite ones. An error from `next` is returned after every earlier
/// sample is written.
pub(crate) fn sample_bilinear_clamp_luma(
    src: &LumaRows<'_>,
    source: SampleSize,
    dst: &mut [u8],
    mut next: impl FnMut() -> EidosResult<SamplePoint>,
) -> EidosResult<CvBackendKind> {
    let plane = src.contiguous_data().filter(|plane| {
        matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
            && source.width == src.width()
            && source.height == src.len()
            && source.width > 0
            && source.height > 0
            && source.width <= 1 << 23
            && source.height <= 1 << 23
            && plane.len() <= i32::MAX as usize
    });
    let (mut xs, mut ys) = ([0f32; POINT_SPAN], [0f32; POINT_SPAN]);
    let (mut lane_samples, mut lane_backend) = (0, CvBackendKind::ScalarSpecialized);
    for span in dst.chunks_mut(POINT_SPAN) {
        let mut count = 0;
        let mut failure = None;
        for (x, y) in xs[..span.len()].iter_mut().zip(&mut ys[..span.len()]) {
            match next() {
                Ok(point) => (*x, *y) = (point.x, point.y),
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            }
            count += 1;
        }
        let (xs, ys, span) = (&xs[..count], &ys[..count], &mut span[..count]);
        let inside = |values: &[f32]| {
            values.iter().fold(true, |inside, value| {
                inside & (value.abs() < vector::LANE_COORDINATE_LIMIT)
            })
        };
        match plane {
            Some(plane) if inside(xs) && inside(ys) => {
                lane_backend = vector::sample_bilinear_clamp_points(
                    plane,
                    [source.width, source.height],
                    [xs, ys],
                    span,
                );
                lane_samples += count;
            }
            _ => {
                for ((&x, &y), out) in xs.iter().zip(ys).zip(span.iter_mut()) {
                    *out = sample_luma_bilinear(
                        BorderMode::Clamp,
                        src,
                        source.width,
                        source.height,
                        x,
                        y,
                    )?;
                }
            }
        }
        if let Some(error) = failure {
            return Err(error);
        }
    }
    Ok(if 2 * lane_samples > dst.len() {
        lane_backend
    } else {
        CvBackendKind::Scalar
    })
}

pub fn sample_luma_roi(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    roi: FrameRoi,
    x: i32,
    y: i32,
) -> EidosResult<u8> {
    sample_luma(
        border,
        src,
        source.width,
        source.height,
        roi.x as i32 + x,
        roi.y as i32 + y,
    )
}

pub fn extract_luma_patch(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = vec![0; patch.width.saturating_mul(patch.height)];
    fill_luma_patch(border, src, source, origin, patch, &mut pixels)?;
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn fill_luma_patch(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
    dst: &mut [u8],
) -> EidosResult<()> {
    validate_patch_size(patch)?;
    if dst.len() != patch.width.saturating_mul(patch.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "borrowed patch buffer length must match patch dimensions",
        });
    }
    let native = matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
        .then(|| src.strided_source_plane())
        .flatten();
    for yy in 0..patch.height {
        // A row inside the source is a slice of a native luma row: copy it
        // whole, whatever the border mode.
        let y = i64::from(origin.y) + yy as i64;
        let (left, right) = (
            i64::from(origin.x),
            i64::from(origin.x) + patch.width as i64,
        );
        if let Some((plane, stride, row_bytes)) = native
            && (0..source.height.min(src.len()) as i64).contains(&y)
            && left >= 0
            && right <= source.width.min(row_bytes) as i64
            && let Some(row) =
                plane.get(y as usize * stride + left as usize..y as usize * stride + right as usize)
        {
            let out = &mut dst[yy * patch.width..(yy + 1) * patch.width];
            patch_rows::copy_row(out, row);
            continue;
        }
        for xx in 0..patch.width {
            dst[yy * patch.width + xx] = sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x.saturating_add(xx as i32),
                origin.y.saturating_add(yy as i32),
            )?;
        }
    }
    Ok(())
}

pub fn extract_luma_patch_subpixel(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    patch: SubpixelPatch,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch.size)?;
    let mut pixels = vec![0; patch.size.width.saturating_mul(patch.size.height)];
    fill_luma_patch_subpixel(border, src, source, patch, &mut pixels)?;
    Ok(LumaPatch {
        width: patch.size.width,
        height: patch.size.height,
        pixels,
    })
}

pub fn fill_luma_patch_subpixel(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    patch: SubpixelPatch,
    dst: &mut [u8],
) -> EidosResult<()> {
    validate_patch_size(patch.size)?;
    if dst.len() != patch.size.width.saturating_mul(patch.size.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "borrowed subpixel patch buffer length must match patch dimensions",
        });
    }
    for yy in 0..patch.size.height {
        for xx in 0..patch.size.width {
            dst[yy * patch.size.width + xx] = sample_luma_bilinear(
                border,
                src,
                source.width,
                source.height,
                patch.origin.x + xx as f32 * patch.step_x,
                patch.origin.y + yy as f32 * patch.step_y,
            )?;
        }
    }
    Ok(())
}

pub fn fill_luma_remap_nearest(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
    fill_luma_remap_nearest_routed(border, src, source, map, dst).map(|_| ())
}

/// [`fill_luma_remap_nearest`], returning the widest kernel backend any row
/// used, identity rows being row copies and the rest sampled pixel by pixel,
/// and the executor that ran the rows.
pub(crate) fn fill_luma_remap_nearest_routed(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<RemapRun> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let plane = rvv::plane(src, source);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let plane = neon::plane(src, source);
    for_each_remap_row(map, dst, |y, map_row, dst_row| {
        if border == BorderMode::Clamp
            && y < source.height
            && map.width <= source.width
            && dense_remap_row_is_identity(map_row, y)
        {
            // The luma of packed and YUYV rows is derived, not stored.
            src.row(y)?.copy_luma_to(dst_row)?;
            return Ok(CvBackendKind::ScalarSpecialized);
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if let Some(plane) = plane
            && rvv::remap_nearest_row(plane, border, map_row, dst_row)
        {
            return Ok(CvBackendKind::Rvv);
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if let Some(plane) = plane
            && neon::remap_nearest_row(plane, border, map_row, dst_row)
        {
            return Ok(CvBackendKind::Neon);
        }
        for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
            if !point.x.is_finite() || !point.y.is_finite() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "dense remap coordinates must be finite",
                });
            }
            *out = sample_luma(
                border,
                src,
                source.width,
                source.height,
                point.x.round() as i32,
                point.y.round() as i32,
            )?;
        }
        Ok(CvBackendKind::Scalar)
    })
}

pub fn fill_luma_remap_bilinear(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
    fill_luma_remap_bilinear_routed(border, src, source, map, dst).map(|_| ())
}

/// [`fill_luma_remap_bilinear`], returning the widest kernel backend any row
/// used, the x86/NEON half-pixel leaf, a clamp-specialized scalar row, or
/// generic per-sample interpolation, and the executor that ran the rows.
pub(crate) fn fill_luma_remap_bilinear_routed(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<RemapRun> {
    for_each_remap_row(map, dst, |_, map_row, dst_row| {
        if border == BorderMode::Clamp
            && let Some(row_backend) =
                fill_luma_remap_bilinear_clamp_row(src, source, map_row, dst_row)?
        {
            return Ok(row_backend);
        }
        for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
            *out =
                sample_luma_bilinear(border, src, source.width, source.height, point.x, point.y)?;
        }
        Ok(CvBackendKind::Scalar)
    })
}

/// The widest backend a dense remap's rows used and the executor that ran
/// them.
pub(crate) type RemapRun = (CvBackendKind, eidos_frame::row_execution::ExecutionSummary);

/// Runs `row(y, map_row, dst_row)` over every row of `map` and `dst`, which
/// returns the backend that wrote the row. Rows go to Rayon when the shared
/// automatic scheduler accepts the output; each row is independent.
fn for_each_remap_row<F>(map: &DenseRemapMap, dst: &mut [u8], row: F) -> EidosResult<RemapRun>
where
    F: Fn(usize, &[RemapPoint], &mut [u8]) -> EidosResult<CvBackendKind> + Sync,
{
    if dst.len() != map.width.saturating_mul(map.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap output length must match map dimensions",
        });
    }
    let serial = eidos_frame::row_execution::ExecutionSummary::serial();
    if map.width == 0 {
        return Ok((CvBackendKind::Scalar, serial));
    }
    #[cfg(feature = "rayon")]
    if eidos_frame::row_execution::auto_prefers_rayon(map.height, dst.len()) {
        use rayon::prelude::*;
        let workers = rayon::current_num_threads();
        let backend = dst
            .par_chunks_mut(map.width)
            .zip(map.points.par_chunks(map.width))
            .enumerate()
            .with_min_len(map.height.div_ceil(workers.saturating_mul(4)).max(1))
            .map(|(y, (dst_row, map_row))| row(y, map_row, dst_row))
            .try_reduce(|| CvBackendKind::Scalar, |a, b| Ok(widest_backend(a, b)))?;
        return Ok((
            backend,
            eidos_frame::row_execution::ExecutionSummary::from_parallelism(
                eidos_core::CvParallelismKind::Rayon,
                workers,
            ),
        ));
    }
    let mut backend = CvBackendKind::Scalar;
    for (y, (dst_row, map_row)) in dst
        .chunks_exact_mut(map.width)
        .zip(map.points.chunks_exact(map.width))
        .enumerate()
    {
        backend = widest_backend(backend, row(y, map_row, dst_row)?);
    }
    Ok((backend, serial))
}

/// The more specialized of two kernel backends: vector over specialized
/// scalar over generic scalar.
fn widest_backend(current: CvBackendKind, row: CvBackendKind) -> CvBackendKind {
    const fn rank(backend: CvBackendKind) -> u8 {
        match backend {
            CvBackendKind::Unknown | CvBackendKind::Scalar => 0,
            CvBackendKind::ScalarSpecialized => 1,
            _ => 2,
        }
    }
    if rank(row) > rank(current) {
        row
    } else {
        current
    }
}

/// Fills one Clamp row through a native-luma route, returning the backend
/// that wrote it, or `None` when the row needs generic sampling.
fn fill_luma_remap_bilinear_clamp_row(
    src: &LumaRows<'_>,
    source: SampleSize,
    map_row: &[RemapPoint],
    dst_row: &mut [u8],
) -> EidosResult<Option<CvBackendKind>> {
    if source.width == 0 || source.height == 0 {
        return Ok(None);
    }
    let Some(first) = map_row.first() else {
        return Ok(Some(CvBackendKind::ScalarSpecialized));
    };
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap coordinates must be finite",
        });
    }

    let first_y_floor = first.y.floor();
    if map_row
        .iter()
        .all(|point| point.y.is_finite() && point.y.floor() == first_y_floor)
    {
        let y0 = (first_y_floor as i32).clamp(0, source.height as i32 - 1) as usize;
        let y1 = (first_y_floor as i32)
            .saturating_add(1)
            .clamp(0, source.height as i32 - 1) as usize;
        let row0 = src.row(y0)?;
        let row1 = src.row(y1)?;
        match (row0.kind(), row1.kind()) {
            (
                LumaSourceKind::Native | LumaSourceKind::Nv12,
                LumaSourceKind::Native | LumaSourceKind::Nv12,
            ) => {
                let data0 = row0.data();
                let data1 = row1.data();
                if data0.len() < source.width || data1.len() < source.width {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "native luma row is shorter than source width",
                    });
                }
                if first.y - first_y_floor == 0.5
                    && source.width >= 2
                    && half_pixel_identity_row(map_row)
                {
                    let interior = dst_row.len().min(source.width - 1);
                    let backend =
                        vector::fill_linear_half_luma_row(data0, data1, &mut dst_row[..interior]);
                    fill_luma_remap_bilinear_clamp_scalar_row(
                        data0,
                        data1,
                        source.width,
                        &map_row[interior..],
                        &mut dst_row[interior..],
                        first_y_floor,
                    )?;
                    return Ok(Some(if interior > 0 {
                        backend
                    } else {
                        CvBackendKind::ScalarSpecialized
                    }));
                }
                // Non-finite or huge coordinates keep the scalar row, which
                // reports the non-finite ones.
                if map_row
                    .iter()
                    .all(|point| point.x.abs() < vector::LANE_COORDINATE_LIMIT)
                {
                    return Ok(Some(vector::fill_linear_clamp_row(
                        [data0, data1],
                        source.width,
                        map_row,
                        first_y_floor,
                        dst_row,
                    )));
                }
                for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
                    if !point.x.is_finite() {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "dense remap coordinates must be finite",
                        });
                    }
                    let x0f = point.x.floor();
                    let fx = point.x - x0f;
                    let fy = point.y - first_y_floor;
                    let x0 = (x0f as i32).clamp(0, source.width as i32 - 1) as usize;
                    let x1 = (x0f as i32)
                        .saturating_add(1)
                        .clamp(0, source.width as i32 - 1) as usize;
                    let p00 = data0[x0] as f32;
                    let p10 = data0[x1] as f32;
                    let p01 = data1[x0] as f32;
                    let p11 = data1[x1] as f32;
                    let top = p00.mul_add(1.0 - fx, p10 * fx);
                    let bottom = p01.mul_add(1.0 - fx, p11 * fx);
                    *out = top.mul_add(1.0 - fy, bottom * fy).round().clamp(0.0, 255.0) as u8;
                }
                return Ok(Some(CvBackendKind::ScalarSpecialized));
            }
            _ => return Ok(None),
        }
    }

    for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap coordinates must be finite",
            });
        }

        let x0f = point.x.floor();
        let y0f = point.y.floor();
        let fx = point.x - x0f;
        let fy = point.y - y0f;
        let x0 = (x0f as i32).clamp(0, source.width as i32 - 1) as usize;
        let y0 = (y0f as i32).clamp(0, source.height as i32 - 1) as usize;
        let x1 = (x0f as i32)
            .saturating_add(1)
            .clamp(0, source.width as i32 - 1) as usize;
        let y1 = (y0f as i32)
            .saturating_add(1)
            .clamp(0, source.height as i32 - 1) as usize;

        let row0 = src.row(y0)?;
        let row1 = src.row(y1)?;
        match (row0.kind(), row1.kind()) {
            (
                LumaSourceKind::Native | LumaSourceKind::Nv12,
                LumaSourceKind::Native | LumaSourceKind::Nv12,
            ) => {
                let data0 = row0.data();
                let data1 = row1.data();
                if data0.len() < source.width || data1.len() < source.width {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "native luma row is shorter than source width",
                    });
                }
                let p00 = data0[x0] as f32;
                let p10 = data0[x1] as f32;
                let p01 = data1[x0] as f32;
                let p11 = data1[x1] as f32;
                let top = p00.mul_add(1.0 - fx, p10 * fx);
                let bottom = p01.mul_add(1.0 - fx, p11 * fx);
                *out = top.mul_add(1.0 - fy, bottom * fy).round().clamp(0.0, 255.0) as u8;
            }
            _ => return Ok(None),
        }
    }
    Ok(Some(CvBackendKind::ScalarSpecialized))
}

fn fill_luma_remap_bilinear_clamp_scalar_row(
    data0: &[u8],
    data1: &[u8],
    source_width: usize,
    map_row: &[RemapPoint],
    dst_row: &mut [u8],
    first_y_floor: f32,
) -> EidosResult<()> {
    for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
        if !point.x.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap coordinates must be finite",
            });
        }
        let x0f = point.x.floor();
        let fx = point.x - x0f;
        let fy = point.y - first_y_floor;
        let x0 = (x0f as i32).clamp(0, source_width as i32 - 1) as usize;
        let x1 = (x0f as i32)
            .saturating_add(1)
            .clamp(0, source_width as i32 - 1) as usize;
        let p00 = data0[x0] as f32;
        let p10 = data0[x1] as f32;
        let p01 = data1[x0] as f32;
        let p11 = data1[x1] as f32;
        let top = p00.mul_add(1.0 - fx, p10 * fx);
        let bottom = p01.mul_add(1.0 - fx, p11 * fx);
        *out = top.mul_add(1.0 - fy, bottom * fy).round().clamp(0.0, 255.0) as u8;
    }
    Ok(())
}

fn half_pixel_identity_row(map_row: &[RemapPoint]) -> bool {
    map_row
        .iter()
        .enumerate()
        .all(|(x, point)| point.x == x as f32 + 0.5)
}

pub(super) fn dense_remap_row_is_identity(points: &[RemapPoint], y: usize) -> bool {
    points
        .iter()
        .enumerate()
        .all(|(x, point)| point.x == x as f32 && point.y == y as f32)
}
