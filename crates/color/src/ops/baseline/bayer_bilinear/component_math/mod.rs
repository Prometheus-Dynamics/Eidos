use super::*;
pub(crate) fn red_site_components(rows: BayerRows<'_>, x: usize) -> (u8, u8, u8) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    (
        center[x],
        avg_bayer_sum4(horizontal_sum + vertical_sum),
        avg_bayer_sum4(diagonal_sum),
    )
}

#[inline(always)]
pub(crate) fn blue_site_components(rows: BayerRows<'_>, x: usize) -> (u8, u8, u8) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    (
        avg_bayer_sum4(diagonal_sum),
        avg_bayer_sum4(horizontal_sum + vertical_sum),
        center[x],
    )
}

#[inline(always)]
pub(crate) fn green_red_horizontal_components<const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    x: usize,
) -> (u8, u8, u8) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    (
        avg_bayer_sum2(horizontal_sum),
        green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x),
        avg_bayer_sum2(vertical_sum),
    )
}

#[inline(always)]
pub(crate) fn green_blue_horizontal_components<const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    x: usize,
) -> (u8, u8, u8) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    (
        avg_bayer_sum2(vertical_sum),
        green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x),
        avg_bayer_sum2(horizontal_sum),
    )
}

#[inline(always)]
pub(crate) fn green_site_value<const GREEN_SMOOTHED: bool>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    x: usize,
) -> u8 {
    if GREEN_SMOOTHED {
        let diagonal_sum =
            top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
        avg_bayer_sum5(center[x] as u16 + diagonal_sum)
    } else {
        center[x]
    }
}

#[inline(always)]
pub(crate) fn write_3ch_pixel<const BGR: bool>(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    let offset = x * 3;
    write_3ch_pixel_at::<BGR>(dst, offset, rgb);
}

#[inline(always)]
pub(crate) fn write_3ch_pixel_at<const BGR: bool>(dst: &mut [u8], offset: usize, rgb: crate::Rgb8) {
    write_3ch_components_at::<BGR>(dst, offset, rgb.r, rgb.g, rgb.b);
}

#[inline(always)]
pub(crate) fn write_3ch_components_at<const BGR: bool>(
    dst: &mut [u8],
    offset: usize,
    r: u8,
    g: u8,
    b: u8,
) {
    if BGR {
        dst[offset] = b;
        dst[offset + 1] = g;
        dst[offset + 2] = r;
    } else {
        dst[offset] = r;
        dst[offset + 1] = g;
        dst[offset + 2] = b;
    }
}

#[inline(always)]
pub(crate) fn write_bilinear_fast_pixel<const BGR: bool, const BPP: usize>(
    pixel: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    if BGR {
        pixel[0] = b;
        pixel[1] = g;
        pixel[2] = r;
    } else {
        pixel[0] = r;
        pixel[1] = g;
        pixel[2] = b;
    }
    if BPP == 4 {
        pixel[3] = 255;
    }
}

#[inline(always)]
pub(crate) fn write_bilinear_fast_components_at<const BGR: bool, const BPP: usize>(
    dst: &mut [u8],
    offset: usize,
    r: u8,
    g: u8,
    b: u8,
) {
    if BGR {
        dst[offset] = b;
        dst[offset + 1] = g;
        dst[offset + 2] = r;
    } else {
        dst[offset] = r;
        dst[offset + 1] = g;
        dst[offset + 2] = b;
    }
    if BPP == 4 {
        dst[offset + 3] = 255;
    }
}

#[inline(always)]
pub(crate) fn write_4ch_pixel<const BGR: bool>(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    let offset = x * 4;
    write_4ch_pixel_at::<BGR>(dst, offset, rgb);
}

#[inline(always)]
pub(crate) fn write_4ch_pixel_at<const BGR: bool>(dst: &mut [u8], offset: usize, rgb: crate::Rgb8) {
    if BGR {
        dst[offset] = rgb.b;
        dst[offset + 1] = rgb.g;
        dst[offset + 2] = rgb.r;
    } else {
        dst[offset] = rgb.r;
        dst[offset + 1] = rgb.g;
        dst[offset + 2] = rgb.b;
    }
    dst[offset + 3] = 255;
}

#[inline(always)]
pub(crate) fn write_rgba_pixel(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    write_rgba_bytes(dst, x, [rgb.r, rgb.g, rgb.b, 255]);
}

#[inline(always)]
pub(crate) fn write_rgba_bytes(dst: &mut [u8], x: usize, bytes: [u8; 4]) {
    let offset = x * 4;
    dst[offset..offset + 4].copy_from_slice(&bytes);
}

#[derive(Clone, Copy)]
pub(crate) struct BayerDemosaicPlan {
    pub(crate) color_indices: [[usize; 2]; 2],
}
