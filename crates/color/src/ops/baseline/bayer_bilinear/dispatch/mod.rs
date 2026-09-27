use super::*;
/// Demosaics `src` into packed `dst` and returns the backend of the interior
/// kernel that ran.
pub(crate) fn demosaic_bayer_to_packed(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    pattern: BayerPattern,
    dst_channels: PackedChannels,
    algorithm: crate::BayerDemosaicAlgorithm,
) -> EidosResult<CvBackendKind> {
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
    result.map(|()| CvBackendKind::ScalarSpecialized)
}
