use super::*;

#[inline(always)]
pub(crate) fn write_bilinear_fast_pair<const BGR: bool, const BPP: usize>(
    pair: &mut [u8],
    first: (u8, u8, u8),
    second: (u8, u8, u8),
) {
    write_bilinear_fast_components_at::<BGR, BPP>(pair, 0, first.0, first.1, first.2);
    write_bilinear_fast_components_at::<BGR, BPP>(pair, BPP, second.0, second.1, second.2);
}

#[inline(always)]
pub(crate) fn demosaic_interior_row_to_3ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    plan: BayerDemosaicPlan,
    pattern: BayerPattern,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    let rgb = demosaic_pixel_from_rows(rows, plan, y, width, 0);
    write_3ch_pixel::<BGR>(dst, 0, rgb);
    let mut x = 1usize;
    let mut offset = 3usize;
    let interior_end = width - 1;
    match (pattern, y & 1 == 0) {
        (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
            while x + 1 < interior_end {
                write_green_red_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(rows, x, dst, offset);
                write_red_pixel_at::<BGR>(rows, x + 1, dst, offset + 3);
                x += 2;
                offset += 6;
            }
            if x < interior_end {
                write_green_red_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(rows, x, dst, offset);
            }
        }
        (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
            while x + 1 < interior_end {
                write_blue_pixel_at::<BGR>(rows, x, dst, offset);
                write_green_blue_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(
                    rows,
                    x + 1,
                    dst,
                    offset + 3,
                );
                x += 2;
                offset += 6;
            }
            if x < interior_end {
                write_blue_pixel_at::<BGR>(rows, x, dst, offset);
            }
        }
        (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
            while x + 1 < interior_end {
                write_green_blue_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(rows, x, dst, offset);
                write_blue_pixel_at::<BGR>(rows, x + 1, dst, offset + 3);
                x += 2;
                offset += 6;
            }
            if x < interior_end {
                write_green_blue_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(rows, x, dst, offset);
            }
        }
        (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
            while x + 1 < interior_end {
                write_red_pixel_at::<BGR>(rows, x, dst, offset);
                write_green_red_horizontal_pixel_at::<BGR, GREEN_SMOOTHED>(
                    rows,
                    x + 1,
                    dst,
                    offset + 3,
                );
                x += 2;
                offset += 6;
            }
            if x < interior_end {
                write_red_pixel_at::<BGR>(rows, x, dst, offset);
            }
        }
    }
    let rgb = demosaic_pixel_from_rows(rows, plan, y, width, width - 1);
    write_3ch_pixel::<BGR>(dst, width - 1, rgb);
}

#[inline(always)]
pub(crate) fn demosaic_interior_row_to_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    plan: BayerDemosaicPlan,
    pattern: BayerPattern,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    let rgb = demosaic_pixel_from_rows(rows, plan, y, width, 0);
    write_4ch_pixel::<BGR>(dst, 0, rgb);
    let mut x = 1usize;
    let mut offset = 4usize;
    let interior_end = width - 1;
    match (pattern, y & 1 == 0) {
        (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
            while x + 1 < interior_end {
                write_green_red_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows, x, dst, offset,
                );
                write_red_pixel_4ch_at::<BGR>(rows, x + 1, dst, offset + 4);
                x += 2;
                offset += 8;
            }
            if x < interior_end {
                write_green_red_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows, x, dst, offset,
                );
            }
        }
        (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
            while x + 1 < interior_end {
                write_blue_pixel_4ch_at::<BGR>(rows, x, dst, offset);
                write_green_blue_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows,
                    x + 1,
                    dst,
                    offset + 4,
                );
                x += 2;
                offset += 8;
            }
            if x < interior_end {
                write_blue_pixel_4ch_at::<BGR>(rows, x, dst, offset);
            }
        }
        (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
            while x + 1 < interior_end {
                write_green_blue_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows, x, dst, offset,
                );
                write_blue_pixel_4ch_at::<BGR>(rows, x + 1, dst, offset + 4);
                x += 2;
                offset += 8;
            }
            if x < interior_end {
                write_green_blue_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows, x, dst, offset,
                );
            }
        }
        (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
            while x + 1 < interior_end {
                write_red_pixel_4ch_at::<BGR>(rows, x, dst, offset);
                write_green_red_horizontal_pixel_4ch_at::<BGR, GREEN_SMOOTHED>(
                    rows,
                    x + 1,
                    dst,
                    offset + 4,
                );
                x += 2;
                offset += 8;
            }
            if x < interior_end {
                write_red_pixel_4ch_at::<BGR>(rows, x, dst, offset);
            }
        }
    }
    let rgb = demosaic_pixel_from_rows(rows, plan, y, width, width - 1);
    write_4ch_pixel::<BGR>(dst, width - 1, rgb);
}
#[inline(always)]
pub(crate) fn write_red_pixel_at<const BGR: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    write_3ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: center[x],
            g: avg_bayer_sum4(horizontal_sum + vertical_sum),
            b: avg_bayer_sum4(diagonal_sum),
        },
    );
}
#[inline(always)]
pub(crate) fn write_red_pixel_4ch_at<const BGR: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    write_4ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: center[x],
            g: avg_bayer_sum4(horizontal_sum + vertical_sum),
            b: avg_bayer_sum4(diagonal_sum),
        },
    );
}

#[inline(always)]
pub(crate) fn write_blue_pixel_at<const BGR: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    write_3ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum4(diagonal_sum),
            g: avg_bayer_sum4(horizontal_sum + vertical_sum),
            b: center[x],
        },
    );
}

#[inline(always)]
pub(crate) fn write_blue_pixel_4ch_at<const BGR: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let diagonal_sum =
        top[x - 1] as u16 + top[x + 1] as u16 + bottom[x - 1] as u16 + bottom[x + 1] as u16;
    write_4ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum4(diagonal_sum),
            g: avg_bayer_sum4(horizontal_sum + vertical_sum),
            b: center[x],
        },
    );
}

#[inline(always)]
pub(crate) fn write_green_red_horizontal_pixel_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
    write_3ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum2(horizontal_sum),
            g: green,
            b: avg_bayer_sum2(vertical_sum),
        },
    );
}

#[inline(always)]
pub(crate) fn write_green_red_horizontal_pixel_4ch_at<
    const BGR: bool,
    const GREEN_SMOOTHED: bool,
>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
    write_4ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum2(horizontal_sum),
            g: green,
            b: avg_bayer_sum2(vertical_sum),
        },
    );
}

#[inline(always)]
pub(crate) fn write_green_blue_horizontal_pixel_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
    write_3ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum2(vertical_sum),
            g: green,
            b: avg_bayer_sum2(horizontal_sum),
        },
    );
}

#[inline(always)]
pub(crate) fn write_green_blue_horizontal_pixel_4ch_at<
    const BGR: bool,
    const GREEN_SMOOTHED: bool,
>(
    rows: BayerRows<'_>,
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let top = rows.rows[0].data;
    let center = rows.rows[1].data;
    let bottom = rows.rows[2].data;
    let horizontal_sum = center[x - 1] as u16 + center[x + 1] as u16;
    let vertical_sum = top[x] as u16 + bottom[x] as u16;
    let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
    write_4ch_pixel_at::<BGR>(
        dst,
        offset,
        crate::Rgb8 {
            r: avg_bayer_sum2(vertical_sum),
            g: green,
            b: avg_bayer_sum2(horizontal_sum),
        },
    );
}
