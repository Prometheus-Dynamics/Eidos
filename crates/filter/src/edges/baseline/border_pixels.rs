pub(crate) use super::*;

pub(crate) fn laplacian_pixel(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let up = sample_luma(border, src, width, height, x as i32, y as i32 - 1)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let left = sample_luma(border, src, width, height, x as i32 - 1, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    Ok((4 * center - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8)
}

pub(crate) fn roberts_pixel(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let diagonal = sample_luma(border, src, width, height, x as i32 + 1, y as i32 + 1)? as i16;
    let gx = center - diagonal;
    let gy = right - down;
    Ok((gx.unsigned_abs() + gy.unsigned_abs()).min(255) as u8)
}
