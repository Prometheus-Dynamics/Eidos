use super::*;
pub(super) fn mean_u8(values: &[u8]) -> u8 {
    let sum: u32 = values.iter().map(|value| *value as u32).sum();
    ((sum + values.len() as u32 / 2) / values.len().max(1) as u32).min(255) as u8
}

pub(super) fn lerp_pixel(a: PixelValue, b: PixelValue, t: f32) -> PixelValue {
    let alpha = match (a.a, b.a) {
        (Some(lhs), Some(rhs)) => Some(lerp_u8(lhs, rhs, t)),
        (Some(lhs), None) => Some(lerp_u8(lhs, 255, t)),
        (None, Some(rhs)) => Some(lerp_u8(255, rhs, t)),
        (None, None) => None,
    };
    PixelValue {
        r: lerp_u8(a.r, b.r, t),
        g: lerp_u8(a.g, b.g, t),
        b: lerp_u8(a.b, b.b, t),
        a: alpha,
    }
}

pub(super) fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    lerp(a as f32, b as f32, t).round().clamp(0.0, 255.0) as u8
}
