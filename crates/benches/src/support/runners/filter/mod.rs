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
    for _ in 0..iterations {
        op.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })?;
        checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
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
    let mut luma = build_luma_frame(size, FourCc::R8)?;
    let mut edge = build_edge_frame(size)?;
    let mut edge_b = build_edge_frame(size)?;
    let mut orientation = build_luma_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "blur_gaussian" => {
            let mut op = GaussianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "blur_median" => {
            let mut op = MedianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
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
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "edge_luma" => {
            let mut op = EdgeLuma::new(EdgeConfig::laplacian());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "sobel_edges" => {
            let mut op = SobelEdges::new();
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "prewitt_edges" => {
            let mut op = EdgeLuma::new(EdgeConfig::prewitt());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "scharr_edges" => {
            let mut op = EdgeLuma::new(EdgeConfig::scharr());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "compute_gradient" => {
            let mut op = GradientOutput::new(EdgeConfig::sobel());
            for _ in 0..iterations {
                op.apply(GradientOutputArgs {
                    src: &src,
                    magnitude: &mut edge,
                    orientation: Some(&mut orientation),
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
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
            let mut op = ConvolveLumaF32::new(plan);
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "contrast_stretch" => {
            let mut op = ContrastStretch::new(ContrastStretchConfig { low: 16, high: 240 });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "min_max_normalize" => {
            let mut op = MinMaxNormalize::new();
            for _ in 0..iterations {
                let (min, max) = op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(u64::from(min) + u64::from(max));
            }
        }
        "apply_lut" => {
            let mut table = [0u8; 256];
            for (index, value) in table.iter_mut().enumerate() {
                *value = 255u8.saturating_sub(index as u8);
            }
            let op = ApplyLut::new(table);
            for _ in 0..iterations {
                op.apply(LutArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "filter_bilateral" => {
            let mut op = BilateralFilter::new(BilateralConfig {
                radius: 1,
                spatial_sigma: 1.5,
                range_sigma: 16.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "filter_local" => {
            let mut op = LocalFilter::new(LocalFilterConfig {
                radius: 1,
                mode: LocalFilterMode::Median,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "denoise_speckles" => {
            let mut op = SpeckleDenoise::new(SpeckleDenoiseConfig {
                radius: 1,
                threshold: 8,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "difference_of_gaussians" => {
            let mut op = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                small_radius: 1,
                large_radius: 2,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "laplacian_of_gaussian" => {
            let mut op = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "non_max_suppression" => {
            let mut op = NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 8 });
            for _ in 0..iterations {
                op.apply(EdgeToEdgeArgs {
                    magnitude: &edge,
                    orientation: &orientation,
                    dst: &mut edge_b,
                })?;
                checksum = checksum.saturating_add(edge_b.as_frame().descriptor().width as u64);
            }
        }
        "build_pyramid" => {
            let mut op = ImagePyramid::new(ImagePyramidConfig {
                levels: 4,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                let output = op.apply(FrameToOwnedPyramidArgs { src: &src })?;
                checksum = checksum.saturating_add(output.levels.len() as u64);
            }
        }
        "gamma_correction" => {
            let mut op = GammaCorrection::new(GammaConfig { gamma: 2.2 });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "equalize_histogram" => {
            let mut op = EqualizeHistogram::new();
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "unsharp_mask" => {
            let mut op = UnsharpMask::new(UnsharpMaskConfig {
                radius: 1,
                amount: 0.75,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "high_boost_sharpen" => {
            let mut op = HighBoostSharpen::new(HighBoostConfig {
                radius: 1,
                boost: 1.5,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "clahe" => {
            let mut op = Clahe::new(ClaheConfig {
                tile_width: 8,
                tile_height: 8,
                clip_limit: 4,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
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

    finish_report_with_scratch(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
    )
}
