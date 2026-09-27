use super::*;

/// Demosaics RGGB (or, with channels swapped, BGGR) rows and returns the
/// backend of the interior kernel: the vector backend when any interior row
/// ran vector registers, otherwise the specialized scalar loop.
#[inline(always)]
pub(crate) fn demosaic_rggb_bilinear_fast<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<CvBackendKind> {
    let plan = BayerDemosaicPlan::new(BayerPattern::Rggb);
    let mut backend = CvBackendKind::ScalarSpecialized;
    // The portable arrays lose to the scalar tables; every other backend
    // runs the vector rows.
    let vector = crate::rows::lane_backend() != CvBackendKind::ScalarSpecialized;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let border_row = y == 0 || y + 1 == height || width < 3;
        let rows = match if border_row {
            demosaic_row_triplet(src_rows, y, height)
        } else {
            demosaic_interior_row_triplet(src_rows, y)
        } {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst = dst_row.data();
        if border_row {
            for (x, pixel) in dst.chunks_exact_mut(BPP).take(width).enumerate() {
                let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                write_bilinear_fast_pixel::<BGR, BPP>(pixel, rgb.r, rgb.g, rgb.b);
            }
            return;
        }

        let top = rows.rows[0].data;
        let center = rows.rows[1].data;
        let bottom = rows.rows[2].data;
        let first = demosaic_pixel_from_rows(rows, plan, y, width, 0);
        write_bilinear_fast_components_at::<BGR, BPP>(dst, 0, first.r, first.g, first.b);

        let interior_end = width - 1;
        // Even rows put red on even columns, odd rows blue on odd ones.
        let even_row = y & 1 == 0;
        let mut x = 1usize;
        if vector {
            let (next, vector_backend) = vector::demosaic_row::<BGR, BPP, GREEN_SMOOTHED>(
                [top, center, bottom],
                dst,
                width,
                x,
                even_row,
                even_row,
            );
            x = next;
            if let Some(vector_backend) = vector_backend {
                backend = vector_backend;
            }
        }
        if y & 1 == 0 {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let red_g = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let red_b = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                let rx = x + 1;
                let red = center[rx];
                let green_red = avg_bayer_sum4(
                    center[rx - 1] as u16
                        + center[rx + 1] as u16
                        + top[rx] as u16
                        + bottom[rx] as u16,
                );
                let blue = avg_bayer_sum4(
                    top[rx - 1] as u16
                        + top[rx + 1] as u16
                        + bottom[rx - 1] as u16
                        + bottom[rx + 1] as u16,
                );
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (red_g, green, red_b),
                    (red, green_red, blue),
                );
                x += 2;
            }
            if x < interior_end {
                let red = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let blue = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, red, green, blue);
            }
        } else {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                let red = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                let gx = x + 1;
                let blue = avg_bayer_sum2(center[gx - 1] as u16 + center[gx + 1] as u16);
                let red_green = avg_bayer_sum2(top[gx] as u16 + bottom[gx] as u16);
                let green_green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, gx);
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (red, green, center[x]),
                    (red_green, green_green, blue),
                );
                x += 2;
            }
            if x < interior_end {
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                let red = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, red, green, center[x]);
            }
        }

        let last = demosaic_pixel_from_rows(rows, plan, y, width, width - 1);
        write_bilinear_fast_components_at::<BGR, BPP>(
            dst,
            (width - 1) * BPP,
            last.r,
            last.g,
            last.b,
        );
    });
    result.map(|()| backend)
}

/// [`demosaic_rggb_bilinear_fast`] for the green-first GBRG/GRBG patterns.
#[inline(always)]
pub(crate) fn demosaic_green_start_bilinear_fast<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
    const RED_FIRST_ON_EVEN: bool,
>(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    pattern: BayerPattern,
) -> EidosResult<CvBackendKind> {
    let plan = BayerDemosaicPlan::new(pattern);
    let mut backend = CvBackendKind::ScalarSpecialized;
    // The portable arrays lose to the scalar tables; every other backend
    // runs the vector rows.
    let vector = crate::rows::lane_backend() != CvBackendKind::ScalarSpecialized;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let border_row = y == 0 || y + 1 == height || width < 3;
        let rows = match if border_row {
            demosaic_row_triplet(src_rows, y, height)
        } else {
            demosaic_interior_row_triplet(src_rows, y)
        } {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst = dst_row.data();
        if border_row {
            for (x, pixel) in dst.chunks_exact_mut(BPP).take(width).enumerate() {
                let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                write_bilinear_fast_pixel::<BGR, BPP>(pixel, rgb.r, rgb.g, rgb.b);
            }
            return;
        }

        let first = demosaic_pixel_from_rows(rows, plan, y, width, 0);
        write_bilinear_fast_components_at::<BGR, BPP>(dst, 0, first.r, first.g, first.b);

        let top = rows.rows[0].data;
        let center = rows.rows[1].data;
        let bottom = rows.rows[2].data;
        let even_row = y & 1 == 0;
        let interior_end = width - 1;
        // Green starts every row, so the primary site is on odd columns of
        // even rows and even columns of odd rows.
        let mut x = 1usize;
        if vector {
            let (next, vector_backend) = vector::demosaic_row::<BGR, BPP, GREEN_SMOOTHED>(
                [top, center, bottom],
                dst,
                width,
                x,
                !even_row,
                RED_FIRST_ON_EVEN == even_row,
            );
            x = next;
            if let Some(vector_backend) = vector_backend {
                backend = vector_backend;
            }
        }
        if RED_FIRST_ON_EVEN && even_row {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let red = center[x];
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                let blue = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                let gx = x + 1;
                let green_red = avg_bayer_sum2(center[gx - 1] as u16 + center[gx + 1] as u16);
                let green_blue = avg_bayer_sum2(top[gx] as u16 + bottom[gx] as u16);
                let green_value = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, gx);
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (red, green, blue),
                    (green_red, green_value, green_blue),
                );
                x += 2;
            }
            if x < interior_end {
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                let blue = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, center[x], green, blue);
            }
        } else if !RED_FIRST_ON_EVEN && even_row {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let red = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                let blue = center[x];
                let gx = x + 1;
                let green_red = avg_bayer_sum2(top[gx] as u16 + bottom[gx] as u16);
                let green_blue = avg_bayer_sum2(center[gx - 1] as u16 + center[gx + 1] as u16);
                let green_value = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, gx);
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (red, green, blue),
                    (green_red, green_value, green_blue),
                );
                x += 2;
            }
            if x < interior_end {
                let red = avg_bayer_sum4(
                    top[x - 1] as u16
                        + top[x + 1] as u16
                        + bottom[x - 1] as u16
                        + bottom[x + 1] as u16,
                );
                let green = avg_bayer_sum4(
                    center[x - 1] as u16 + center[x + 1] as u16 + top[x] as u16 + bottom[x] as u16,
                );
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, red, green, center[x]);
            }
        } else if RED_FIRST_ON_EVEN {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let green_red = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green_blue = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let green_value = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                let bx = x + 1;
                let red = avg_bayer_sum4(
                    top[bx - 1] as u16
                        + top[bx + 1] as u16
                        + bottom[bx - 1] as u16
                        + bottom[bx + 1] as u16,
                );
                let blue_green = avg_bayer_sum4(
                    center[bx - 1] as u16
                        + center[bx + 1] as u16
                        + top[bx] as u16
                        + bottom[bx] as u16,
                );
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (green_red, green_value, green_blue),
                    (red, blue_green, center[bx]),
                );
                x += 2;
            }
            if x < interior_end {
                let red = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let blue = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, red, green, blue);
            }
        } else {
            for pair in dst[x * BPP..interior_end * BPP].chunks_exact_mut(BPP * 2) {
                let green_red = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let green_blue = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green_value = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                let rx = x + 1;
                let red_green = avg_bayer_sum4(
                    center[rx - 1] as u16
                        + center[rx + 1] as u16
                        + top[rx] as u16
                        + bottom[rx] as u16,
                );
                let blue = avg_bayer_sum4(
                    top[rx - 1] as u16
                        + top[rx + 1] as u16
                        + bottom[rx - 1] as u16
                        + bottom[rx + 1] as u16,
                );
                write_bilinear_fast_pair::<BGR, BPP>(
                    pair,
                    (green_red, green_value, green_blue),
                    (center[rx], red_green, blue),
                );
                x += 2;
            }
            if x < interior_end {
                let red = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let blue = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, x * BPP, red, green, blue);
            }
        }

        let last = demosaic_pixel_from_rows(rows, plan, y, width, width - 1);
        write_bilinear_fast_components_at::<BGR, BPP>(
            dst,
            (width - 1) * BPP,
            last.r,
            last.g,
            last.b,
        );
    });
    result.map(|()| backend)
}
