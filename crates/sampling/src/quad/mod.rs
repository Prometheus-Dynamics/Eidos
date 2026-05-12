use super::*;
pub fn extract_quad_luma_patch(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    quad: SampleQuad,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for y in 0..patch.height {
        let v = (y as f32 + 0.5) / patch.height as f32;
        for x in 0..patch.width {
            let u = (x as f32 + 0.5) / patch.width as f32;
            let point = sample_quad_point(quad, u, v);
            pixels.push(sample_luma_bilinear(
                border,
                src,
                source.width,
                source.height,
                point.x,
                point.y,
            )?);
        }
    }
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn extract_quad_color_patch(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    quad: SampleQuad,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for y in 0..patch.height {
        let v = (y as f32 + 0.5) / patch.height as f32;
        for x in 0..patch.width {
            let u = (x as f32 + 0.5) / patch.width as f32;
            let point = sample_quad_point(quad, u, v);
            pixels.push(sample_pixel_value_bilinear(
                border,
                src,
                source.width,
                source.height,
                point.x,
                point.y,
            )?);
        }
    }
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn sample_quad_point(quad: SampleQuad, u: f32, v: f32) -> SamplePoint {
    let p00 = quad.corners[0];
    let p10 = quad.corners[1];
    let p11 = quad.corners[2];
    let p01 = quad.corners[3];
    let top = SamplePoint {
        x: lerp(p00.x, p10.x, u),
        y: lerp(p00.y, p10.y, u),
    };
    let bottom = SamplePoint {
        x: lerp(p01.x, p11.x, u),
        y: lerp(p01.y, p11.y, u),
    };
    SamplePoint {
        x: lerp(top.x, bottom.x, v),
        y: lerp(top.y, bottom.y, v),
    }
}
