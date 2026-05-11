use super::*;
use std::sync::OnceLock;
pub(super) fn convert_packed_color(
    args: ColorConvertArgs<'_>,
    convert: fn(
        eidos_frame::PackedChannels,
        eidos_frame::PackedChannels,
        usize,
        eidos_core::VisibleRows<'_>,
        &mut eidos_core::VisibleRowsMut<'_>,
    ) -> EidosResult<()>,
) -> EidosResult<()> {
    validate_same_dimensions(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    let width = args.src.plane_shape(0)?.width;
    let src_rows = args.src.visible_rows(0)?;
    let mut dst_rows = dst.frame().visible_rows_mut(0)?;
    convert(src_channels, dst_channels, width, src_rows, &mut dst_rows)
}

pub(super) fn convert_packed_color_roi<F>(
    args: ColorConvertRoiArgs<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgba8) -> Rgba8,
{
    validate_same_dimensions(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    validate_roi(args.src, args.roi)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    let src_bpp = src_channels.bytes_per_pixel();
    let dst_bpp = dst_channels.bytes_per_pixel();
    let src_rows = args.src.visible_rows(0)?;
    let mut dst_rows = args.dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err()
            || y < args.roi.y as usize
            || y >= (args.roi.y + args.roi.height) as usize
        {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color ROI conversion source row is outside frame data",
            });
            return;
        };
        for x in args.roi.x as usize..(args.roi.x + args.roi.width) as usize {
            let src_start = x * src_bpp;
            let dst_start = x * dst_bpp;
            let Some(src_pixel) = src_row.data().get(src_start..src_start + src_bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI conversion source pixel is outside row data",
                });
                return;
            };
            let Some(dst_pixel) = dst_row.data().get_mut(dst_start..dst_start + dst_bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI conversion destination pixel is outside row data",
                });
                return;
            };
            write_rgba8(
                dst_pixel,
                dst_channels,
                convert(read_rgba8(src_pixel, src_channels)),
            );
        }
    });
    result
}

pub(super) fn alpha_rows(frame: &mut eidos_core::FrameLease, premultiply: bool) -> EidosResult<()> {
    let writable = validate_writable(frame)?;
    let channels = match writable.format_class() {
        FrameFormatClass::PackedColor(PackedChannels::Rgba | PackedChannels::Bgra) => {
            match writable.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => unreachable!(),
            }
        }
        FrameFormatClass::PackedColor(_) => return Ok(()),
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.descriptor().fourcc,
            });
        }
    };
    let width = frame.plane_shape(0)?.width;
    let bpp = channels.bytes_per_pixel();
    let (r_index, g_index, b_index, a_index) = alpha_offsets(channels);
    let table = if premultiply {
        alpha_premultiply_table()
    } else {
        alpha_unpremultiply_table()
    };
    let mut rows = frame.visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for pixel in row.data().chunks_exact_mut(bpp).take(width) {
            let offset = pixel[a_index] as usize * 256;
            pixel[r_index] = table[offset + pixel[r_index] as usize];
            pixel[g_index] = table[offset + pixel[g_index] as usize];
            pixel[b_index] = table[offset + pixel[b_index] as usize];
        }
    });
    Ok(())
}

fn alpha_premultiply_table() -> &'static Box<[u8; 256 * 256]> {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for alpha in 0..256 {
            for value in 0..256 {
                table[alpha * 256 + value] = ((value as u16 * alpha as u16 + 127) / 255) as u8;
            }
        }
        table
    })
}

fn alpha_unpremultiply_table() -> &'static Box<[u8; 256 * 256]> {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for value in 0..256 {
            table[value] = value as u8;
        }
        for alpha in 1..256 {
            for value in 0..256 {
                table[alpha * 256 + value] =
                    ((value as u16 * 255 + alpha as u16 / 2) / alpha as u16).min(255) as u8;
            }
        }
        table
    })
}

fn alpha_offsets(channels: PackedChannels) -> (usize, usize, usize, usize) {
    match channels {
        PackedChannels::Rgba => (0, 1, 2, 3),
        PackedChannels::Bgra => (2, 1, 0, 3),
        PackedChannels::Rgb | PackedChannels::Bgr => unreachable!(),
    }
}

pub(super) fn luma_rows_with_coefficients(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    coefficients: LumaCoefficients,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            });
            return;
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "packed color pixel is outside row data",
                });
                return;
            };
            let rgb = eidos_frame::read_rgb8(pixel, channels);
            *dst = rgb8_to_luma(rgb, coefficients);
        }
    });
    result
}

pub(super) fn luma_roi(
    channels: PackedChannels,
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
    roi: FrameRoi,
    coefficients: LumaCoefficients,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma ROI source row is outside frame data",
            });
            return;
        };
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "luma ROI pixel is outside frame data",
                });
                return;
            };
            dst_row.data()[x] = rgb8_to_luma(eidos_frame::read_rgb8(pixel, channels), coefficients);
        }
    });
    result
}

pub(super) fn copy_single_plane_to_luma(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::LumaFrame,
) -> EidosResult<()> {
    let width = src.plane_shape(0)?.width;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Bayer luma source row is outside frame data",
            });
            return;
        };
        dst_row.data()[..width].copy_from_slice(&src_row.data()[..width]);
    });
    result
}

pub(super) fn demosaic_bayer_to_packed(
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
        if !border_row {
            let top = rows.rows[0].data;
            let center = rows.rows[1].data;
            let bottom = rows.rows[2].data;
            if top[..width] == center[..width] && center[..width] == bottom[..width] {
                match dst_channels {
                    PackedChannels::Rgb => match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<false, 3, false>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<false, 3, true>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                    },
                    PackedChannels::Bgr => match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<true, 3, false>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<true, 3, true>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                    },
                    PackedChannels::Rgba => match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<false, 4, false>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<false, 4, true>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                    },
                    PackedChannels::Bgra => match algorithm {
                        crate::BayerDemosaicAlgorithm::Bilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<true, 4, false>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                        crate::BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 => {
                            demosaic_pattern_equal_rows_to_packed::<true, 4, true>(
                                center,
                                plan,
                                pattern,
                                y,
                                width,
                                dst_row.data(),
                            );
                        }
                    },
                }
                return;
            }
        }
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

fn demosaic_rggb_bilinear_fast<const BGR: bool, const BPP: usize, const GREEN_SMOOTHED: bool>(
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
        if top[..width] == center[..width] && center[..width] == bottom[..width] {
            demosaic_rggb_equal_rows_to_packed::<BGR, BPP, GREEN_SMOOTHED>(
                center, plan, y, width, dst,
            );
            return;
        }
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
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red_g, green, red_b);

                let rx = x + 1;
                let green = avg_bayer_sum4(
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
                write_bilinear_fast_components_at::<BGR, BPP>(
                    dst,
                    offset + BPP,
                    center[rx],
                    green,
                    blue,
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
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red, green, center[x]);

                let gx = x + 1;
                let blue = avg_bayer_sum2(center[gx - 1] as u16 + center[gx + 1] as u16);
                let red = avg_bayer_sum2(top[gx] as u16 + bottom[gx] as u16);
                let green = green_site_value::<GREEN_SMOOTHED>(top, center, bottom, gx);
                write_bilinear_fast_components_at::<BGR, BPP>(dst, offset + BPP, red, green, blue);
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

fn demosaic_rggb_equal_rows_to_packed<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    row: &[u8],
    plan: BayerDemosaicPlan,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    if BPP == 3 {
        demosaic_rggb_equal_rows_to_3ch::<BGR, GREEN_SMOOTHED>(row, plan, y, width, dst);
        return;
    }
    if BPP == 4 {
        demosaic_pattern_equal_rows_to_4ch::<BGR, GREEN_SMOOTHED>(
            row,
            plan,
            BayerPattern::Rggb,
            y,
            width,
            dst,
        );
        return;
    }
    let first = demosaic_equal_rows_pixel(row, plan, y, width, 0);
    write_bilinear_fast_components_at::<BGR, BPP>(dst, 0, first.r, first.g, first.b);

    let mut x = 1usize;
    let mut offset = BPP;
    let interior_end = width - 1;
    if y & 1 == 0 {
        while x + 1 < interior_end {
            let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
            let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red, green, row[x]);

            let rx = x + 1;
            let neighbor = avg_bayer_sum2(row[rx - 1] as u16 + row[rx + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(
                dst,
                offset + BPP,
                row[rx],
                avg_bayer_sum4(row[rx - 1] as u16 + row[rx + 1] as u16 + u16::from(row[rx]) * 2),
                neighbor,
            );
            x += 2;
            offset += BPP * 2;
        }
        if x < interior_end {
            let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
            let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(dst, offset, red, green, row[x]);
        }
    } else {
        while x + 1 < interior_end {
            let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(
                dst,
                offset,
                neighbor,
                avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                row[x],
            );

            let gx = x + 1;
            let green = equal_row_green_site::<GREEN_SMOOTHED>(row, gx);
            let blue = avg_bayer_sum2(row[gx - 1] as u16 + row[gx + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(dst, offset + BPP, row[gx], green, blue);
            x += 2;
            offset += BPP * 2;
        }
        if x < interior_end {
            let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_bilinear_fast_components_at::<BGR, BPP>(
                dst,
                offset,
                neighbor,
                avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                row[x],
            );
        }
    }

    if width > 1 {
        let last = demosaic_equal_rows_pixel(row, plan, y, width, width - 1);
        write_bilinear_fast_components_at::<BGR, BPP>(
            dst,
            (width - 1) * BPP,
            last.r,
            last.g,
            last.b,
        );
    }
}

fn demosaic_rggb_equal_rows_to_3ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    plan: BayerDemosaicPlan,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    let first = demosaic_equal_rows_pixel(row, plan, y, width, 0);
    write_3ch_components_at::<BGR>(dst, 0, first.r, first.g, first.b);

    let interior_end = width - 1;
    let pair_count = interior_end.saturating_sub(1) / 2;
    let mut x = 1usize;
    let quad_count = pair_count / 2;
    for quad in dst[3..].chunks_exact_mut(12).take(quad_count) {
        if y & 1 == 0 {
            let (first, second) = quad.split_at_mut(6);
            write_rggb_equal_row_even_pair::<BGR, GREEN_SMOOTHED>(row, x, first);
            write_rggb_equal_row_even_pair::<BGR, GREEN_SMOOTHED>(row, x + 2, second);
        } else {
            let (first, second) = quad.split_at_mut(6);
            write_rggb_equal_row_odd_pair::<BGR, GREEN_SMOOTHED>(row, x, first);
            write_rggb_equal_row_odd_pair::<BGR, GREEN_SMOOTHED>(row, x + 2, second);
        }
        x += 4;
    }
    if pair_count & 1 != 0 {
        let offset = x * 3;
        if y & 1 == 0 {
            write_rggb_equal_row_even_pair::<BGR, GREEN_SMOOTHED>(
                row,
                x,
                &mut dst[offset..offset + 6],
            );
        } else {
            write_rggb_equal_row_odd_pair::<BGR, GREEN_SMOOTHED>(
                row,
                x,
                &mut dst[offset..offset + 6],
            );
        }
        x += 2;
    }

    if x < interior_end {
        let offset = x * 3;
        if y & 1 == 0 {
            let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
            let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_3ch_components_at::<BGR>(dst, offset, red, green, row[x]);
        } else {
            let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
            write_3ch_components_at::<BGR>(
                dst,
                offset,
                neighbor,
                avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                row[x],
            );
        }
    }

    if width > 1 {
        let last = demosaic_equal_rows_pixel(row, plan, y, width, width - 1);
        write_3ch_components_at::<BGR>(dst, (width - 1) * 3, last.r, last.g, last.b);
    }
}

#[inline(always)]
fn write_rggb_equal_row_even_pair<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
    let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_3ch_pair_components::<BGR>(
        dst,
        red,
        green,
        row[x],
        row[x + 1],
        avg_bayer_sum4(row[x] as u16 + row[x + 2] as u16 + u16::from(row[x + 1]) * 2),
        avg_bayer_sum2(row[x] as u16 + row[x + 2] as u16),
    );
}

#[inline(always)]
fn write_rggb_equal_row_odd_pair<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    let green = avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2);
    let gx = x + 1;
    write_3ch_pair_components::<BGR>(
        dst,
        neighbor,
        green,
        row[x],
        row[gx],
        equal_row_green_site::<GREEN_SMOOTHED>(row, gx),
        avg_bayer_sum2(row[gx - 1] as u16 + row[gx + 1] as u16),
    );
}

#[inline(always)]
fn write_bggr_equal_row_even_pair<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
    let blue = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_3ch_pair_components::<BGR>(
        dst,
        row[x],
        green,
        blue,
        avg_bayer_sum2(row[x] as u16 + row[x + 2] as u16),
        avg_bayer_sum4(row[x] as u16 + row[x + 2] as u16 + u16::from(row[x + 1]) * 2),
        row[x + 1],
    );
}

#[inline(always)]
fn write_bggr_equal_row_odd_pair<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    let green = avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2);
    let gx = x + 1;
    write_3ch_pair_components::<BGR>(
        dst,
        row[x],
        green,
        neighbor,
        avg_bayer_sum2(row[gx - 1] as u16 + row[gx + 1] as u16),
        equal_row_green_site::<GREEN_SMOOTHED>(row, gx),
        row[gx],
    );
}

#[inline(always)]
fn write_rggb_equal_row_even_pair_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
    let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_4ch_pair_components::<BGR>(
        dst,
        red,
        green,
        row[x],
        row[x + 1],
        avg_bayer_sum4(row[x] as u16 + row[x + 2] as u16 + u16::from(row[x + 1]) * 2),
        avg_bayer_sum2(row[x] as u16 + row[x + 2] as u16),
    );
}

#[inline(always)]
fn write_rggb_equal_row_odd_pair_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    let green = avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2);
    let gx = x + 1;
    write_4ch_pair_components::<BGR>(
        dst,
        neighbor,
        green,
        row[x],
        row[gx],
        equal_row_green_site::<GREEN_SMOOTHED>(row, gx),
        avg_bayer_sum2(row[gx - 1] as u16 + row[gx + 1] as u16),
    );
}

#[inline(always)]
fn write_bggr_equal_row_even_pair_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
    let blue = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_4ch_pair_components::<BGR>(
        dst,
        row[x],
        green,
        blue,
        avg_bayer_sum2(row[x] as u16 + row[x + 2] as u16),
        avg_bayer_sum4(row[x] as u16 + row[x + 2] as u16 + u16::from(row[x + 1]) * 2),
        row[x + 1],
    );
}

#[inline(always)]
fn write_bggr_equal_row_odd_pair_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    let green = avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2);
    let gx = x + 1;
    write_4ch_pair_components::<BGR>(
        dst,
        row[x],
        green,
        neighbor,
        avg_bayer_sum2(row[gx - 1] as u16 + row[gx + 1] as u16),
        equal_row_green_site::<GREEN_SMOOTHED>(row, gx),
        row[gx],
    );
}

fn demosaic_equal_rows_pixel(
    row: &[u8],
    plan: BayerDemosaicPlan,
    y: usize,
    width: usize,
    x: usize,
) -> crate::Rgb8 {
    let mut sums = [0u16; 3];
    let mut counts = [0u16; 3];
    let x_start = x.saturating_sub(1);
    let x_end = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y - 1..=y + 1 {
        for xx in x_start..=x_end {
            let index = plan.color_index(xx, yy);
            sums[index] += row[xx] as u16;
            counts[index] += 1;
        }
    }
    let measured = row[x];
    let measured_index = plan.color_index(x, y);
    crate::Rgb8 {
        r: average_or_measured(0, measured_index, sums[0], counts[0], measured),
        g: average_or_measured(1, measured_index, sums[1], counts[1], measured),
        b: average_or_measured(2, measured_index, sums[2], counts[2], measured),
    }
}

fn demosaic_pattern_equal_rows_to_packed<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    row: &[u8],
    plan: BayerDemosaicPlan,
    pattern: BayerPattern,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    if BPP == 3 {
        demosaic_pattern_equal_rows_to_3ch::<BGR, GREEN_SMOOTHED>(
            row, plan, pattern, y, width, dst,
        );
        return;
    }
    if BPP == 4 {
        demosaic_pattern_equal_rows_to_4ch::<BGR, GREEN_SMOOTHED>(
            row, plan, pattern, y, width, dst,
        );
        return;
    }
    let first = demosaic_equal_rows_pixel(row, plan, y, width, 0);
    write_bilinear_fast_components_at::<BGR, BPP>(dst, 0, first.r, first.g, first.b);

    let mut x = 1usize;
    let mut offset = BPP;
    let interior_end = width - 1;
    match (pattern, y & 1 == 0) {
        (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
            while x + 1 < interior_end {
                write_equal_green_red_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row, x, dst, offset,
                );
                write_equal_red_pixel_at::<BGR, BPP>(row, x + 1, dst, offset + BPP);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                write_equal_green_red_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row, x, dst, offset,
                );
            }
        }
        (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
            while x + 1 < interior_end {
                write_equal_blue_pixel_at::<BGR, BPP>(row, x, dst, offset);
                write_equal_green_blue_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row,
                    x + 1,
                    dst,
                    offset + BPP,
                );
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                write_equal_blue_pixel_at::<BGR, BPP>(row, x, dst, offset);
            }
        }
        (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
            while x + 1 < interior_end {
                write_equal_green_blue_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row, x, dst, offset,
                );
                write_equal_blue_pixel_at::<BGR, BPP>(row, x + 1, dst, offset + BPP);
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                write_equal_green_blue_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row, x, dst, offset,
                );
            }
        }
        (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
            while x + 1 < interior_end {
                write_equal_red_pixel_at::<BGR, BPP>(row, x, dst, offset);
                write_equal_green_red_horizontal_pixel_at::<BGR, BPP, GREEN_SMOOTHED>(
                    row,
                    x + 1,
                    dst,
                    offset + BPP,
                );
                x += 2;
                offset += BPP * 2;
            }
            if x < interior_end {
                write_equal_red_pixel_at::<BGR, BPP>(row, x, dst, offset);
            }
        }
    }

    if width > 1 {
        let last = demosaic_equal_rows_pixel(row, plan, y, width, width - 1);
        write_bilinear_fast_components_at::<BGR, BPP>(
            dst,
            (width - 1) * BPP,
            last.r,
            last.g,
            last.b,
        );
    }
}

fn demosaic_pattern_equal_rows_to_3ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    plan: BayerDemosaicPlan,
    pattern: BayerPattern,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    let first = demosaic_equal_rows_pixel(row, plan, y, width, 0);
    write_3ch_components_at::<BGR>(dst, 0, first.r, first.g, first.b);

    let interior_end = width - 1;
    let pair_count = interior_end.saturating_sub(1) / 2;
    let mut x = 1usize;
    match (pattern, y & 1 == 0) {
        (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
            for pair in dst[3..].chunks_exact_mut(6).take(pair_count) {
                write_rggb_equal_row_even_pair::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
            for pair in dst[3..].chunks_exact_mut(6).take(pair_count) {
                write_rggb_equal_row_odd_pair::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
            for pair in dst[3..].chunks_exact_mut(6).take(pair_count) {
                write_bggr_equal_row_even_pair::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
            for pair in dst[3..].chunks_exact_mut(6).take(pair_count) {
                write_bggr_equal_row_odd_pair::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
    }

    if x < interior_end {
        let offset = x * 3;
        match (pattern, y & 1 == 0) {
            (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
                let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
                let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_3ch_components_at::<BGR>(dst, offset, red, green, row[x]);
            }
            (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
                let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_3ch_components_at::<BGR>(
                    dst,
                    offset,
                    neighbor,
                    avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                    row[x],
                );
            }
            (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
                let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
                let blue = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_3ch_components_at::<BGR>(dst, offset, row[x], green, blue);
            }
            (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
                let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_3ch_components_at::<BGR>(
                    dst,
                    offset,
                    row[x],
                    avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                    neighbor,
                );
            }
        }
    }

    if width > 1 {
        let last = demosaic_equal_rows_pixel(row, plan, y, width, width - 1);
        write_3ch_components_at::<BGR>(dst, (width - 1) * 3, last.r, last.g, last.b);
    }
}

fn demosaic_pattern_equal_rows_to_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
    row: &[u8],
    plan: BayerDemosaicPlan,
    pattern: BayerPattern,
    y: usize,
    width: usize,
    dst: &mut [u8],
) {
    let first = demosaic_equal_rows_pixel(row, plan, y, width, 0);
    write_4ch_pixel_at::<BGR>(dst, 0, first);

    let interior_end = width - 1;
    let pair_count = interior_end.saturating_sub(1) / 2;
    let mut x = 1usize;
    match (pattern, y & 1 == 0) {
        (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
            for pair in dst[4..].chunks_exact_mut(8).take(pair_count) {
                write_rggb_equal_row_even_pair_4ch::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
            for pair in dst[4..].chunks_exact_mut(8).take(pair_count) {
                write_rggb_equal_row_odd_pair_4ch::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
            for pair in dst[4..].chunks_exact_mut(8).take(pair_count) {
                write_bggr_equal_row_even_pair_4ch::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
        (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
            for pair in dst[4..].chunks_exact_mut(8).take(pair_count) {
                write_bggr_equal_row_odd_pair_4ch::<BGR, GREEN_SMOOTHED>(row, x, pair);
                x += 2;
            }
        }
    }

    if x < interior_end {
        let offset = x * 4;
        match (pattern, y & 1 == 0) {
            (BayerPattern::Rggb, true) | (BayerPattern::Gbrg, false) => {
                let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
                let red = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_bilinear_fast_components_at::<BGR, 4>(dst, offset, red, green, row[x]);
            }
            (BayerPattern::Rggb, false) | (BayerPattern::Gbrg, true) => {
                let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_bilinear_fast_components_at::<BGR, 4>(
                    dst,
                    offset,
                    neighbor,
                    avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                    row[x],
                );
            }
            (BayerPattern::Bggr, true) | (BayerPattern::Grbg, false) => {
                let green = equal_row_green_site::<GREEN_SMOOTHED>(row, x);
                let blue = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_bilinear_fast_components_at::<BGR, 4>(dst, offset, row[x], green, blue);
            }
            (BayerPattern::Bggr, false) | (BayerPattern::Grbg, true) => {
                let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
                write_bilinear_fast_components_at::<BGR, 4>(
                    dst,
                    offset,
                    row[x],
                    avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
                    neighbor,
                );
            }
        }
    }

    if width > 1 {
        let last = demosaic_equal_rows_pixel(row, plan, y, width, width - 1);
        write_4ch_pixel_at::<BGR>(dst, (width - 1) * 4, last);
    }
}

#[inline(always)]
fn equal_row_green_site<const GREEN_SMOOTHED: bool>(row: &[u8], x: usize) -> u8 {
    if GREEN_SMOOTHED {
        avg_bayer_sum5(row[x] as u16 + 2 * u16::from(row[x - 1]) + 2 * u16::from(row[x + 1]))
    } else {
        row[x]
    }
}

#[inline(always)]
fn write_equal_red_pixel_at<const BGR: bool, const BPP: usize>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_bilinear_fast_components_at::<BGR, BPP>(
        dst,
        offset,
        row[x],
        avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
        neighbor,
    );
}

#[inline(always)]
fn write_equal_blue_pixel_at<const BGR: bool, const BPP: usize>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    let neighbor = avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16);
    write_bilinear_fast_components_at::<BGR, BPP>(
        dst,
        offset,
        neighbor,
        avg_bayer_sum4(row[x - 1] as u16 + row[x + 1] as u16 + u16::from(row[x]) * 2),
        row[x],
    );
}

#[inline(always)]
fn write_equal_green_red_horizontal_pixel_at<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    write_bilinear_fast_components_at::<BGR, BPP>(
        dst,
        offset,
        avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16),
        equal_row_green_site::<GREEN_SMOOTHED>(row, x),
        row[x],
    );
}

#[inline(always)]
fn write_equal_green_blue_horizontal_pixel_at<
    const BGR: bool,
    const BPP: usize,
    const GREEN_SMOOTHED: bool,
>(
    row: &[u8],
    x: usize,
    dst: &mut [u8],
    offset: usize,
) {
    write_bilinear_fast_components_at::<BGR, BPP>(
        dst,
        offset,
        row[x],
        equal_row_green_site::<GREEN_SMOOTHED>(row, x),
        avg_bayer_sum2(row[x - 1] as u16 + row[x + 1] as u16),
    );
}

fn demosaic_interior_row_to_3ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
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

fn demosaic_interior_row_to_4ch<const BGR: bool, const GREEN_SMOOTHED: bool>(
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
fn write_red_pixel_at<const BGR: bool>(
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
fn write_red_pixel_4ch_at<const BGR: bool>(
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
fn write_blue_pixel_at<const BGR: bool>(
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
fn write_blue_pixel_4ch_at<const BGR: bool>(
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
fn write_green_red_horizontal_pixel_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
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
fn write_green_red_horizontal_pixel_4ch_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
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
fn write_green_blue_horizontal_pixel_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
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
fn write_green_blue_horizontal_pixel_4ch_at<const BGR: bool, const GREEN_SMOOTHED: bool>(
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
fn green_site_value<const GREEN_SMOOTHED: bool>(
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
fn write_3ch_pixel<const BGR: bool>(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    let offset = x * 3;
    write_3ch_pixel_at::<BGR>(dst, offset, rgb);
}

#[inline(always)]
fn write_3ch_pixel_at<const BGR: bool>(dst: &mut [u8], offset: usize, rgb: crate::Rgb8) {
    write_3ch_components_at::<BGR>(dst, offset, rgb.r, rgb.g, rgb.b);
}

#[inline(always)]
fn write_3ch_components_at<const BGR: bool>(dst: &mut [u8], offset: usize, r: u8, g: u8, b: u8) {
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
fn write_3ch_pair_components<const BGR: bool>(
    dst: &mut [u8],
    r0: u8,
    g0: u8,
    b0: u8,
    r1: u8,
    g1: u8,
    b1: u8,
) {
    if BGR {
        dst[0] = b0;
        dst[1] = g0;
        dst[2] = r0;
        dst[3] = b1;
        dst[4] = g1;
        dst[5] = r1;
    } else {
        dst[0] = r0;
        dst[1] = g0;
        dst[2] = b0;
        dst[3] = r1;
        dst[4] = g1;
        dst[5] = b1;
    }
}

#[inline(always)]
fn write_4ch_pair_components<const BGR: bool>(
    dst: &mut [u8],
    r0: u8,
    g0: u8,
    b0: u8,
    r1: u8,
    g1: u8,
    b1: u8,
) {
    if BGR {
        dst[0] = b0;
        dst[1] = g0;
        dst[2] = r0;
        dst[4] = b1;
        dst[5] = g1;
        dst[6] = r1;
    } else {
        dst[0] = r0;
        dst[1] = g0;
        dst[2] = b0;
        dst[4] = r1;
        dst[5] = g1;
        dst[6] = b1;
    }
    dst[3] = 255;
    dst[7] = 255;
}

#[inline(always)]
fn write_bilinear_fast_pixel<const BGR: bool, const BPP: usize>(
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
fn write_bilinear_fast_components_at<const BGR: bool, const BPP: usize>(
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
fn write_4ch_pixel<const BGR: bool>(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    let offset = x * 4;
    write_4ch_pixel_at::<BGR>(dst, offset, rgb);
}

#[inline(always)]
fn write_4ch_pixel_at<const BGR: bool>(dst: &mut [u8], offset: usize, rgb: crate::Rgb8) {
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
fn write_rgba_pixel(dst: &mut [u8], x: usize, rgb: crate::Rgb8) {
    write_rgba_bytes(dst, x, [rgb.r, rgb.g, rgb.b, 255]);
}

#[inline(always)]
fn write_rgba_bytes(dst: &mut [u8], x: usize, bytes: [u8; 4]) {
    let offset = x * 4;
    dst[offset..offset + 4].copy_from_slice(&bytes);
}

#[derive(Clone, Copy)]
struct BayerDemosaicPlan {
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
struct BayerRow<'a> {
    y: usize,
    data: &'a [u8],
}

#[derive(Clone, Copy)]
struct BayerRows<'a> {
    rows: [BayerRow<'a>; 3],
    len: usize,
    center: &'a [u8],
}

fn demosaic_row_triplet<'a>(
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

fn demosaic_interior_row_triplet<'a>(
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

fn demosaic_pixel_from_rows(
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
fn avg_bayer_sum2(sum: u16) -> u8 {
    ((sum + 1) >> 1) as u8
}

#[inline(always)]
fn avg_bayer_sum4(sum: u16) -> u8 {
    ((sum + 2) >> 2) as u8
}

#[inline(always)]
fn avg_bayer_sum5(sum: u16) -> u8 {
    ((sum + 2) / 5) as u8
}

fn average_or_measured(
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

pub(super) fn validate_roi(frame: &eidos_core::FrameLease, roi: FrameRoi) -> EidosResult<()> {
    if roi.width == 0
        || roi.height == 0
        || roi.x.saturating_add(roi.width) > frame.descriptor().width
        || roi.y.saturating_add(roi.height) > frame.descriptor().height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "color ROI must be non-empty and inside frame bounds",
        });
    }
    Ok(())
}

pub(super) fn mask_packed_roi(
    config: &ColorMaskConfig,
    channels: PackedChannels,
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::MaskFrame,
    roi: FrameRoi,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color ROI source row is outside frame data",
            });
            return;
        };
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI pixel is outside frame data",
                });
                return;
            };
            dst_row.data()[x] = if color_matches(config, read_rgba8(pixel, channels)) {
                255
            } else {
                0
            };
        }
    });
    result
}

pub(super) fn collect_roi_pixels(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    roi: FrameRoi,
) -> EidosResult<Vec<Rgba8>> {
    let bpp = channels.bytes_per_pixel();
    let rows = src.visible_rows(0)?;
    let mut pixels = Vec::with_capacity((roi.width as usize) * (roi.height as usize));
    for y in roi.y as usize..(roi.y + roi.height) as usize {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "color ROI row is outside frame data",
        })?;
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let pixel =
                row.data()
                    .get(start..start + bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "color ROI pixel is outside frame data",
                    })?;
            pixels.push(read_rgba8(pixel, channels));
        }
    }
    Ok(pixels)
}

pub(super) fn collect_masked_pixels(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    mask: &eidos_core::MaskFrame,
) -> EidosResult<Vec<Rgba8>> {
    let bpp = channels.bytes_per_pixel();
    let width = src.plane_shape(0)?.width;
    let src_rows = src.visible_rows(0)?;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let mut pixels = Vec::new();
    for y in 0..src_rows.len() {
        let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "masked color row is outside frame data",
        })?;
        let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "masked color mask row is outside mask data",
        })?;
        for x in 0..width {
            if mask_row.data()[x] == 0 {
                continue;
            }
            let start = x * bpp;
            pixels.push(read_rgba8(
                src_row.data().get(start..start + bpp).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "masked color pixel is outside frame data",
                    },
                )?,
                channels,
            ));
        }
    }
    Ok(pixels)
}

pub(super) fn stats_from_rgba(
    channel_count: usize,
    pixels: &[Rgba8],
) -> EidosResult<ColorStatsResult> {
    let mut count = 0u64;
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for pixel in pixels {
        count += 1;
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .iter()
            .enumerate()
            .take(channel_count)
        {
            sum[channel] += *value as u64;
            sum_sq[channel] += (*value as u64) * (*value as u64);
            min[channel] = min[channel].min(*value);
            max[channel] = max[channel].max(*value);
        }
    }
    if count == 0 {
        min = [0; 4];
    }
    let mut mean = [0.0; 4];
    let mut stddev = [0.0; 4];
    for channel in 0..channel_count {
        mean[channel] = sum[channel] as f64 / count.max(1) as f64;
        let mean_sq = sum_sq[channel] as f64 / count.max(1) as f64;
        stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
    }
    Ok(ColorStatsResult {
        channel_count,
        count,
        mean,
        stddev,
        min,
        max,
    })
}
