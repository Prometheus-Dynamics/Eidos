pub(crate) use super::*;
pub(crate) fn demosaic_bayer_to_packed(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    pattern: BayerPattern,
    dst_channels: PackedChannels,
    algorithm: crate::BayerDemosaicAlgorithm,
) -> EidosResult<()> {
    let width = src.descriptor().width as usize;
    let height = src.descriptor().height as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    if pattern == BayerPattern::Rggb {
        match dst_channels {
            PackedChannels::Rgb => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 3, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 3, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Bgr => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 3, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 3, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Rgba => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 4, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 4, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Bgra => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 4, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 4, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
        }
    }
    if pattern == BayerPattern::Bggr {
        match dst_channels {
            PackedChannels::Rgb => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 3, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 3, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Bgr => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 3, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 3, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Rgba => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 4, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<true, 4, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
            PackedChannels::Bgra => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 4, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_rggb_bilinear_fast::<false, 4, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                    );
                }
            },
        }
    }
    if pattern == BayerPattern::Gbrg {
        match dst_channels {
            PackedChannels::Rgb => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 3, false, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 3, true, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Bgr => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 3, false, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 3, true, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Rgba => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 4, false, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 4, true, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Bgra => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 4, false, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 4, true, false>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
        }
    }
    if pattern == BayerPattern::Grbg {
        match dst_channels {
            PackedChannels::Rgb => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 3, false, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 3, true, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Bgr => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 3, false, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 3, true, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Rgba => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 4, false, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<false, 4, true, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
            PackedChannels::Bgra => match algorithm {
                crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 4, false, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
                crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                    return demosaic_green_start_bilinear_fast::<true, 4, true, true>(
                        &src_rows,
                        &mut dst_rows,
                        width,
                        height,
                        pattern,
                    );
                }
            },
        }
    }
    let plan = BayerDemosaicPlan::new(pattern);
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let border_row = y == 0 || y + 1 == height || width < 3;
        let rows = match if border_row {
            demosaic_row_triplet(&src_rows, y, height)
        } else {
            demosaic_interior_row_triplet(&src_rows, y)
        } {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        match dst_channels {
            PackedChannels::Rgb => {
                let dst = dst_row.data();
                if border_row {
                    for (x, pixel) in dst.chunks_exact_mut(3).take(width).enumerate() {
                        let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                        pixel[0] = rgb.r;
                        pixel[1] = rgb.g;
                        pixel[2] = rgb.b;
                    }
                } else {
                    match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_interior_row_to_3ch::<false, false>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_interior_row_to_3ch::<false, true>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                    }
                }
            }
            PackedChannels::Bgr => {
                let dst = dst_row.data();
                if border_row {
                    for (x, pixel) in dst.chunks_exact_mut(3).take(width).enumerate() {
                        let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                        pixel[0] = rgb.b;
                        pixel[1] = rgb.g;
                        pixel[2] = rgb.r;
                    }
                } else {
                    match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_interior_row_to_3ch::<true, false>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_interior_row_to_3ch::<true, true>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                    }
                }
            }
            PackedChannels::Rgba => {
                let dst = dst_row.data();
                if border_row {
                    for x in 0..width {
                        let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                        write_rgba_pixel(dst, x, rgb);
                    }
                } else {
                    match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_interior_row_to_4ch::<false, false>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_interior_row_to_4ch::<false, true>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                    }
                }
            }
            PackedChannels::Bgra => {
                let dst = dst_row.data();
                if border_row {
                    for (x, pixel) in dst.chunks_exact_mut(4).take(width).enumerate() {
                        let rgb = demosaic_pixel_from_rows(rows, plan, y, width, x);
                        pixel[0] = rgb.b;
                        pixel[1] = rgb.g;
                        pixel[2] = rgb.r;
                        pixel[3] = 255;
                    }
                } else {
                    match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_interior_row_to_4ch::<true, false>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_interior_row_to_4ch::<true, true>(
                                rows, plan, pattern, y, width, dst,
                            );
                        }
                    }
                }
            }
        }
    });
    result
}

pub(crate) fn demosaic_rggb_bilinear_fast<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let plan = BayerDemosaicPlan::new(BayerPattern::Rggb);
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
        let mut x = 1usize;
        let mut offset = BPP;
        if y & 1 == 0 {
            while x + 1 < interior_end {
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
                write_bilinear_fast_pair_at::<BGR, BPP>(
                    dst,
                    offset,
                    (red_g, green, red_b),
                    (red, green_red, blue),
                );
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                let red = avg_bayer_sum2(center[x - 1] as u16 + center[x + 1] as u16);
                let blue = avg_bayer_sum2(top[x] as u16 + bottom[x] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red, green, blue);
            }
        } else {
            while x + 1 < interior_end {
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
                write_bilinear_fast_pair_at::<BGR, BPP>(
                    dst,
                    offset,
                    (red, green, center[x]),
                    (red_green, green_green, blue),
                );
                x += 2;
                offset += BPP * 2;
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
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red, green, center[x]);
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
    result
}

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
) -> EidosResult<()> {
    let plan = BayerDemosaicPlan::new(pattern);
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

        let even_row = y & 1 == 0;
        let interior_end = width - 1;
        let mut x = 1usize;
        let mut offset = BPP;
        if RED_FIRST_ON_EVEN && even_row {
            while x + 1 < interior_end {
                let first = red_site_components(rows, x);
                let second = green_red_horizontal_components::<GREEN_SMOOTHED>(rows, x + 1);
                write_bilinear_fast_pair_at::<BGR, BPP>(dst, offset, first, second);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                let (r, g, b) = red_site_components(rows, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, r, g, b);
            }
        } else if !RED_FIRST_ON_EVEN && even_row {
            while x + 1 < interior_end {
                let first = blue_site_components(rows, x);
                let second = green_blue_horizontal_components::<GREEN_SMOOTHED>(rows, x + 1);
                write_bilinear_fast_pair_at::<BGR, BPP>(dst, offset, first, second);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                let (r, g, b) = blue_site_components(rows, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, r, g, b);
            }
        } else if RED_FIRST_ON_EVEN {
            while x + 1 < interior_end {
                let first = green_blue_horizontal_components::<GREEN_SMOOTHED>(rows, x);
                let second = blue_site_components(rows, x + 1);
                write_bilinear_fast_pair_at::<BGR, BPP>(dst, offset, first, second);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                let (r, g, b) = green_blue_horizontal_components::<GREEN_SMOOTHED>(rows, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, r, g, b);
            }
        } else {
            while x + 1 < interior_end {
                let first = green_red_horizontal_components::<GREEN_SMOOTHED>(rows, x);
                let second = red_site_components(rows, x + 1);
                write_bilinear_fast_pair_at::<BGR, BPP>(dst, offset, first, second);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                let (r, g, b) = green_red_horizontal_components::<GREEN_SMOOTHED>(rows, x);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, r, g, b);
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
    result
}

#[inline(always)]
pub(crate) fn write_bilinear_fast_pair_at<const BGR: bool, const BPP: usize>(
    dst: &mut [u8],
    offset: usize,
    first: (u8, u8, u8),
    second: (u8, u8, u8),
) {
    let pair = &mut dst[offset..offset + BPP * 2];
    write_bilinear_fast_components_at::<BGR, BPP>(pair, 0, first.0, first.1, first.2);
    write_bilinear_fast_components_at::<BGR, BPP>(pair, BPP, second.0, second.1, second.2);
}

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

#[inline(always)]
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
    color_indices: [[usize; 2]; 2],
}

impl BayerDemosaicPlan {
    fn new(pattern: BayerPattern) -> Self {
        let mut color_indices = [[0; 2]; 2];
        for (y, row) in color_indices.iter_mut().enumerate() {
            for (x, index) in row.iter_mut().enumerate() {
                *index = match pattern.sample_color(x, y) {
                    eidos_frame::BayerSampleColor::Red => 0,
                    eidos_frame::BayerSampleColor::Green => 1,
                    eidos_frame::BayerSampleColor::Blue => 2,
                };
            }
        }
        Self { color_indices }
    }

    #[inline]
    fn color_index(self, x: usize, y: usize) -> usize {
        self.color_indices[y & 1][x & 1]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BayerRow<'a> {
    y: usize,
    data: &'a [u8],
}

#[derive(Clone, Copy)]
pub(crate) struct BayerRows<'a> {
    rows: [BayerRow<'a>; 3],
    len: usize,
    center: &'a [u8],
}

pub(crate) fn demosaic_row_triplet<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
    height: usize,
) -> EidosResult<BayerRows<'a>> {
    let start_y = y.saturating_sub(1);
    let end_y = y.saturating_add(1).min(height.saturating_sub(1));
    let center = rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let mut out = [BayerRow { y, data: center }; 3];
    let mut len = 0usize;
    for yy in start_y..=end_y {
        out[len] = BayerRow {
            y: yy,
            data: rows
                .row(yy)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Bayer demosaic source row is outside frame data",
                })?
                .data(),
        };
        len += 1;
    }
    Ok(BayerRows {
        rows: out,
        len,
        center,
    })
}

pub(crate) fn demosaic_interior_row_triplet<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
) -> EidosResult<BayerRows<'a>> {
    let top = rows
        .row(y - 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let center = rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    let bottom = rows
        .row(y + 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Bayer demosaic source row is outside frame data",
        })?
        .data();
    Ok(BayerRows {
        rows: [
            BayerRow {
                y: y - 1,
                data: top,
            },
            BayerRow { y, data: center },
            BayerRow {
                y: y + 1,
                data: bottom,
            },
        ],
        len: 3,
        center,
    })
}

pub(crate) fn demosaic_pixel_from_rows(
    rows: BayerRows<'_>,
    plan: BayerDemosaicPlan,
    y: usize,
    width: usize,
    x: usize,
) -> crate::Rgb8 {
    let mut sums = [0u16; 3];
    let mut counts = [0u16; 3];
    let x_start = x.saturating_sub(1);
    let x_end = x.saturating_add(1).min(width.saturating_sub(1));
    for row in rows.rows.iter().take(rows.len).copied() {
        for xx in x_start..=x_end {
            let value = row.data[xx] as u16;
            let index = plan.color_index(xx, row.y);
            sums[index] += value;
            counts[index] += 1;
        }
    }
    let measured = rows.center[x];
    let measured_index = plan.color_index(x, y);
    crate::Rgb8 {
        r: average_or_measured(0, measured_index, sums[0], counts[0], measured),
        g: average_or_measured(1, measured_index, sums[1], counts[1], measured),
        b: average_or_measured(2, measured_index, sums[2], counts[2], measured),
    }
}

#[inline(always)]
pub(crate) fn avg_bayer_sum2(sum: u16) -> u8 {
    ((sum + 1) >> 1) as u8
}

#[inline(always)]
pub(crate) fn avg_bayer_sum4(sum: u16) -> u8 {
    ((sum + 2) >> 2) as u8
}

#[inline(always)]
pub(crate) fn avg_bayer_sum5(sum: u16) -> u8 {
    ((sum + 2) / 5) as u8
}

pub(crate) fn average_or_measured(
    channel_index: usize,
    measured_index: usize,
    sum: u16,
    count: u16,
    measured: u8,
) -> u8 {
    if channel_index == measured_index {
        measured
    } else if count > 0 {
        ((sum + count / 2) / count) as u8
    } else {
        measured
    }
}
