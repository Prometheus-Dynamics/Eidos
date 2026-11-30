use super::*;
pub(crate) fn run_box_blur_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let mut op = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            op.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })?;
            checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
        }
        Ok(())
    })?;
    finish_report(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        op.metrics(),
    )
}

pub(crate) fn run_filter_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    const SHARPEN_3X3: &[i16] = &[0, -1, 0, -1, 5, -1, 0, -1, 0];
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let luma_format = if matches!(row.input_format, FourCc::R8 | FourCc::GREY) {
        row.input_format
    } else {
        FourCc::R8
    };
    let mut luma = build_luma_frame(size, luma_format)?;
    // Edge rows write `edge`; non-maximum suppression reads it and writes
    // `edge_b` in the same format, so both follow the row's output format.
    let mut edge = build_edge_frame(size, row.output_format)?;
    let mut edge_b = build_edge_frame(size, row.output_format)?;
    let mut orientation = build_luma_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;
    let mut retained_buffer_bytes = 0usize;
    let operation_metrics;

    match row.operation {
        "blur_gaussian" => {
            let mut op = GaussianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "blur_median" => {
            let mut op = MedianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_pixels();
            operation_metrics = Some(op.metrics().clone());
        }
        "blur_median_radius2" => {
            let mut op = MedianBlur::new(BlurConfig {
                radius: 2,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_pixels();
            operation_metrics = Some(op.metrics().clone());
        }
        "convolve_luma" => {
            let mut op = ConvolveLuma::new(ConvolutionConfig {
                kernel: SHARPEN_3X3,
                width: 3,
                height: 3,
                divisor: 1,
                offset: 0,
                border: BorderMode::Clamp,
                normalization: KernelNormalization::None,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "edge_luma" => {
            let mut op =
                EdgeLuma::new(EdgeConfig::laplacian()).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "canny" => {
            let mut op = Canny::new(CannyConfig::new(40.0, 120.0))
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "sobel_edges" => {
            let mut op = SobelEdges::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "prewitt_edges" => {
            let mut op =
                EdgeLuma::new(EdgeConfig::prewitt()).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "scharr_edges" => {
            let mut op =
                EdgeLuma::new(EdgeConfig::scharr()).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "compute_gradient" => {
            let mut op = GradientOutput::new(EdgeConfig::sobel());
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(GradientOutputArgs {
                        src: (&src).into(),
                        magnitude: &mut edge,
                        orientation: Some(&mut orientation),
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "convolve_luma_f32" => {
            let plan = F32KernelPlan::new(F32KernelConfig {
                kernel: vec![0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0],
                width: 3,
                height: 3,
                anchor_x: 1,
                anchor_y: 1,
                scale: 1.0,
                offset: 0.0,
                border: BorderMode::Clamp,
            })?;
            let mut op = ConvolveLumaF32::new(plan).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "contrast_stretch" => {
            let mut op = ContrastStretch::new(ContrastStretchConfig { low: 16, high: 240 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "tile_percentile_contrast_stretch" => {
            let mut op = TilePercentileContrastStretch::new(TilePercentileContrastConfig {
                tile_width: 32,
                tile_height: 32,
                low_percentile_milli: 20,
                high_percentile_milli: 980,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "tile_mean_stddev_normalize" => {
            let mut op = TileMeanStddevNormalize::new(TileMeanStddevNormalizeConfig {
                tile_width: 32,
                tile_height: 32,
                target_mean: 128,
                target_stddev: 48,
                min_stddev: 4,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "tile_mean_stddev_fixed_point_normalize" => {
            let mut op = TileMeanStddevFixedPointNormalize::new(TileMeanStddevNormalizeConfig {
                tile_width: 32,
                tile_height: 32,
                target_mean: 128,
                target_stddev: 48,
                min_stddev: 4,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "integral_mean_stddev_normalize" => {
            let mut op = IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
                radius: 8,
                target_mean: 128,
                target_stddev: 48,
                min_stddev: 4,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "row_ring_mean_stddev_normalize" => {
            let mut op = RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig {
                radius: 8,
                target_mean: 128,
                target_stddev: 48,
                min_stddev: 4,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "tile_mean_gain_map_correction" => {
            let mut op = TileMeanGainMapCorrection::new(TileMeanGainMapConfig {
                tile_width: 32,
                tile_height: 32,
                target_mean: 128,
                min_mean: 8,
                max_gain_milli: 4000,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "min_max_normalize" => {
            let mut op = MinMaxNormalize::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let (min, max) = op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(u64::from(min) + u64::from(max));
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "apply_lut" => {
            let mut table = [0u8; 256];
            for (index, value) in table.iter_mut().enumerate() {
                *value = 255u8.saturating_sub(index as u8);
            }
            let mut op = ApplyLut::new(table).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LutArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "filter_bilateral" => {
            let mut op = BilateralFilter::new(BilateralConfig {
                radius: 1,
                spatial_sigma: 1.5,
                range_sigma: 16.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "filter_fast_guided" => {
            let mut op = FastGuidedFilter::new(FastGuidedFilterConfig {
                radius: 2,
                epsilon: 64.0,
                subsampling: 4,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "filter_local" => {
            let mut op = LocalFilter::new(LocalFilterConfig {
                radius: 1,
                mode: LocalFilterMode::Median,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_pixels();
            operation_metrics = Some(op.metrics().clone());
        }
        "filter_local_range_radius2" => {
            let mut op = LocalFilter::new(LocalFilterConfig {
                radius: 2,
                mode: LocalFilterMode::Range,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_pixels();
            operation_metrics = Some(op.metrics().clone());
        }
        "denoise_speckles" => {
            let mut op = SpeckleDenoise::new(SpeckleDenoiseConfig {
                radius: 1,
                threshold: 8,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_pixels();
            operation_metrics = Some(op.metrics().clone());
        }
        "difference_of_gaussians" => {
            let mut op = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                small_radius: 1,
                large_radius: 2,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "laplacian_of_gaussian" => {
            let mut op = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                radius: 1,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut edge,
                    })?;
                    checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "non_max_suppression" => {
            let mut op = NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 8 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(EdgeToEdgeArgs {
                        magnitude: &edge,
                        orientation: &orientation,
                        dst: &mut edge_b,
                    })?;
                    checksum = checksum.saturating_add(edge_b.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "build_pyramid" => {
            let mut op = ImagePyramid::new(ImagePyramidConfig {
                levels: 4,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            let mut output = ImagePyramidOutput::default();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply_into(FrameToOwnedPyramidArgs { src: (&src).into() }, &mut output)?;
                    checksum = checksum.saturating_add(output.levels.len() as u64);
                }
                Ok(())
            })?;
            retained_buffer_bytes = output.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "gamma_correction" => {
            let mut op = GammaCorrection::new(GammaConfig { gamma: 2.2 })
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "log_intensity_correction" => {
            let mut op = LogIntensityCorrection::new(LogIntensityConfig { gain: 8.0 })
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "equalize_histogram" => {
            let mut op = EqualizeHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "unsharp_mask" => {
            let mut op = UnsharpMask::new(UnsharpMaskConfig {
                radius: 1,
                amount: 0.75,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "high_boost_sharpen" => {
            let mut op = HighBoostSharpen::new(HighBoostConfig {
                radius: 1,
                boost: 1.5,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "clahe" => {
            let mut op = Clahe::new(ClaheConfig {
                tile_width: 8,
                tile_height: 8,
                clip_limit: 4,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "clahe_64bin" => {
            let mut op = Clahe64::new(ClaheConfig {
                tile_width: 8,
                tile_height: 8,
                clip_limit: 4,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                    checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.retained_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "filter operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        scratch_high_water_bytes,
        retained_buffer_bytes,
    )
}
