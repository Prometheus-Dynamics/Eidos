use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub fn sample_luma_bilinear(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> EidosResult<u8> {
    if !x.is_finite() || !y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sample coordinates must be finite",
        });
    }

    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let x1 = x0.saturating_add(1);
    let y1 = y0.saturating_add(1);

    let p00 = sample_luma(border, src, width, height, x0, y0)? as f32;
    let p10 = sample_luma(border, src, width, height, x1, y0)? as f32;
    let p01 = sample_luma(border, src, width, height, x0, y1)? as f32;
    let p11 = sample_luma(border, src, width, height, x1, y1)? as f32;

    let top = p00.mul_add(1.0 - fx, p10 * fx);
    let bottom = p01.mul_add(1.0 - fx, p11 * fx);
    Ok(top.mul_add(1.0 - fy, bottom * fy).round().clamp(0.0, 255.0) as u8)
}

pub fn sample_luma_area(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) -> EidosResult<u8> {
    if !x0.is_finite()
        || !y0.is_finite()
        || !x1.is_finite()
        || !y1.is_finite()
        || x1 <= x0
        || y1 <= y0
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "area sample bounds must be finite and ordered",
        });
    }
    let ix0 = x0.floor() as i32;
    let iy0 = y0.floor() as i32;
    let ix1 = x1.ceil() as i32;
    let iy1 = y1.ceil() as i32;
    let mut weighted = 0.0f32;
    let mut area = 0.0f32;
    for y in iy0..iy1 {
        for x in ix0..ix1 {
            let overlap_x = (x1.min((x + 1) as f32) - x0.max(x as f32)).max(0.0);
            let overlap_y = (y1.min((y + 1) as f32) - y0.max(y as f32)).max(0.0);
            let weight = overlap_x * overlap_y;
            if weight > 0.0 {
                weighted +=
                    sample_luma(border, src, source.width, source.height, x, y)? as f32 * weight;
                area += weight;
            }
        }
    }
    Ok((weighted / area.max(f32::EPSILON))
        .round()
        .clamp(0.0, 255.0) as u8)
}

pub fn sample_cell_luma(
    mode: CellSamplerMode,
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    cell: SampleSize,
) -> EidosResult<u8> {
    validate_patch_size(cell)?;
    let len = cell.width * cell.height;
    let center_index = len / 2;
    let mut sum = 0u32;
    let mut majority_count = 0usize;
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    let mut center_value = 0u8;
    let threshold = match mode {
        CellSamplerMode::Majority { threshold } => threshold,
        _ => 0,
    };
    let mut index = 0usize;
    for yy in 0..cell.height {
        for xx in 0..cell.width {
            let value = sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x.saturating_add(xx as i32),
                origin.y.saturating_add(yy as i32),
            )?;
            sum += value as u32;
            if value >= threshold {
                majority_count += 1;
            }
            min_value = min_value.min(value);
            max_value = max_value.max(value);
            if index == center_index {
                center_value = value;
            }
            index += 1;
        }
    }
    let mean = ((sum + len as u32 / 2) / len.max(1) as u32).min(255) as u8;
    Ok(match mode {
        CellSamplerMode::Mean => mean,
        CellSamplerMode::Majority { threshold } => {
            let _ = threshold;
            if majority_count * 2 >= len { 255 } else { 0 }
        }
        CellSamplerMode::Min => min_value,
        CellSamplerMode::Max => max_value,
        CellSamplerMode::AdaptiveThreshold { offset } => {
            let mean = mean as i16;
            let center = center_value as i16;
            if center >= mean.saturating_sub(offset) {
                255
            } else {
                0
            }
        }
    })
}
