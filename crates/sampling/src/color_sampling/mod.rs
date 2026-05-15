use super::*;
pub fn sample_rgb8(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<Rgb8> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_rgb8(pixel, src.channels()))
}

pub fn sample_rgba8(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<Rgba8> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_rgba8(pixel, src.channels()))
}

pub fn sample_pixel_value(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<PixelValue> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_pixel_value(pixel, src.channels()))
}

pub fn sample_pixel_value_bilinear(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> EidosResult<PixelValue> {
    if !x.is_finite() || !y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color sample coordinates must be finite",
        });
    }
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let p00 = sample_pixel_value(border, src, width, height, x0, y0)?;
    let p10 = sample_pixel_value(border, src, width, height, x0 + 1, y0)?;
    let p01 = sample_pixel_value(border, src, width, height, x0, y0 + 1)?;
    let p11 = sample_pixel_value(border, src, width, height, x0 + 1, y0 + 1)?;
    Ok(lerp_pixel(
        lerp_pixel(p00, p10, fx),
        lerp_pixel(p01, p11, fx),
        fy,
    ))
}

pub fn extract_color_patch(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = vec![PixelValue::luma(0); patch.width.saturating_mul(patch.height)];
    fill_color_patch(border, src, source, origin, patch, &mut pixels)?;
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn extract_color_patch_subpixel(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: SamplePoint,
    step_x: f32,
    step_y: f32,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = vec![PixelValue::luma(0); patch.width.saturating_mul(patch.height)];
    fill_color_patch_subpixel(
        border,
        src,
        source,
        origin,
        step_x,
        step_y,
        patch,
        &mut pixels,
    )?;
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn fill_color_patch(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
    dst: &mut [PixelValue],
) -> EidosResult<()> {
    validate_patch_size(patch)?;
    if dst.len() != patch.width.saturating_mul(patch.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "borrowed color patch buffer length must match patch dimensions",
        });
    }
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            dst[yy * patch.width + xx] = sample_pixel_value(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as i32,
                origin.y + yy as i32,
            )?;
        }
    }
    Ok(())
}

pub fn fill_color_patch_subpixel(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: SamplePoint,
    step_x: f32,
    step_y: f32,
    patch: SampleSize,
    dst: &mut [PixelValue],
) -> EidosResult<()> {
    validate_patch_size(patch)?;
    if dst.len() != patch.width.saturating_mul(patch.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "borrowed subpixel color patch buffer length must match patch dimensions",
        });
    }
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            dst[yy * patch.width + xx] = sample_pixel_value_bilinear(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as f32 * step_x,
                origin.y + yy as f32 * step_y,
            )?;
        }
    }
    Ok(())
}

pub(super) fn sample_packed_pixel(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<&[u8]> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color source frame has no sampleable pixels",
        });
    };
    src.row(y)?.pixel(x)
}
