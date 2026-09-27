use super::*;
use eidos_core::CvBackendKind;
use eidos_frame::LumaSourceKind;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;
pub fn sample_luma(
    border: BorderMode,
    src: LumaRows<'_>,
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

pub fn sample_luma_roi(
    border: BorderMode,
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    for yy in 0..patch.height {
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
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
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
    fill_luma_remap_nearest_routed(border, src, source, map, dst).map(|_| ())
}

/// [`fill_luma_remap_nearest`], returning the widest kernel backend any row
/// used: identity rows are row copies, the rest sample pixel by pixel.
pub(crate) fn fill_luma_remap_nearest_routed(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let mut backend = CvBackendKind::Scalar;
    if dst.len() != map.width.saturating_mul(map.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap output length must match map dimensions",
        });
    }
    for y in 0..map.height {
        let row_start = y * map.width;
        let row_end = row_start + map.width;
        let map_row = &map.points[row_start..row_end];
        let dst_row = &mut dst[row_start..row_end];
        if border == BorderMode::Clamp
            && y < source.height
            && map.width <= source.width
            && dense_remap_row_is_identity(map_row, y)
        {
            let src_row = src.row(y)?;
            dst_row.copy_from_slice(&src_row.data()[..map.width]);
            backend = widest_backend(backend, CvBackendKind::ScalarSpecialized);
            continue;
        }
        for (x, out) in dst_row.iter_mut().enumerate() {
            let point = map_row[x];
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
    }
    Ok(backend)
}

pub fn fill_luma_remap_bilinear(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
    fill_luma_remap_bilinear_routed(border, src, source, map, dst).map(|_| ())
}

/// [`fill_luma_remap_bilinear`], returning the widest kernel backend any row
/// used: the x86/NEON half-pixel leaf, a clamp-specialized scalar row, or
/// generic per-sample interpolation.
pub(crate) fn fill_luma_remap_bilinear_routed(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let mut backend = CvBackendKind::Scalar;
    if dst.len() != map.width.saturating_mul(map.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap output length must match map dimensions",
        });
    }
    for y in 0..map.height {
        let row_start = y * map.width;
        let row_end = row_start + map.width;
        let map_row = &map.points[row_start..row_end];
        let dst_row = &mut dst[row_start..row_end];
        if border == BorderMode::Clamp
            && let Some(row_backend) =
                fill_luma_remap_bilinear_clamp_row(src, source, map_row, dst_row)?
        {
            backend = widest_backend(backend, row_backend);
            continue;
        }
        for (point, out) in map_row.iter().zip(dst_row.iter_mut()) {
            *out =
                sample_luma_bilinear(border, src, source.width, source.height, point.x, point.y)?;
        }
    }
    Ok(backend)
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
    src: LumaRows<'_>,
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
                #[cfg(any(
                    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                    all(feature = "neon", target_arch = "aarch64")
                ))]
                if first.y - first_y_floor == 0.5
                    && source.width >= 2
                    && half_pixel_identity_row(map_row)
                {
                    let interior = dst_row.len().min(source.width - 1);
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    let (written, vector_backend) = (
                        neon::fill_linear_half_luma_row(data0, data1, &mut dst_row[..interior], 0),
                        CvBackendKind::Neon,
                    );
                    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
                    let (written, vector_backend) = (
                        x86::fill_linear_half_luma_row(data0, data1, &mut dst_row[..interior], 0),
                        CvBackendKind::X86Sse2,
                    );
                    fill_luma_remap_bilinear_clamp_scalar_row(
                        data0,
                        data1,
                        source.width,
                        &map_row[written..],
                        &mut dst_row[written..],
                        first_y_floor,
                    )?;
                    return Ok(Some(if written > 0 {
                        vector_backend
                    } else {
                        CvBackendKind::ScalarSpecialized
                    }));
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

#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
))]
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

#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
))]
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
