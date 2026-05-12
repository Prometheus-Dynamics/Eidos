use super::*;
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
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x.saturating_add(xx as i32),
                origin.y.saturating_add(yy as i32),
            )?);
        }
    }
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
    origin: SamplePoint,
    step_x: f32,
    step_y: f32,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_luma_bilinear(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as f32 * step_x,
                origin.y + yy as f32 * step_y,
            )?);
        }
    }
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn fill_luma_remap_nearest(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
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
    Ok(())
}

pub(super) fn dense_remap_row_is_identity(points: &[RemapPoint], y: usize) -> bool {
    points
        .iter()
        .enumerate()
        .all(|(x, point)| point.x == x as f32 && point.y == y as f32)
}
