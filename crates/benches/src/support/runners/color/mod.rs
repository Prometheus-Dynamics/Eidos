use super::*;
pub(crate) fn run_color_to_luma_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let mut op = ColorToLuma::new().with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            op.apply(ColorToLumaArgs {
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

pub(crate) fn run_color_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_frame(size, row.output_format)?;
    let mut frame = build_frame(size, row.input_format)?;
    let mask_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        FourCc::R8
    };
    let mask_output_format = if MASK_NATIVE.contains(&row.output_format) {
        row.output_format
    } else {
        FourCc::R8
    };
    let mask = build_mask_frame(size, mask_format)?;
    let mask_b = build_mask_frame(size, mask_format)?;
    let mut mask_dst = build_mask_frame(size, mask_output_format)?;
    let mut luma_dst = if MASK_NATIVE.contains(&row.output_format) {
        Some(build_luma_frame(size, row.output_format)?)
    } else {
        None
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;
    let operation_metrics;

    match row.operation {
        "threshold_color" => {
            let mut op = ColorMask::new(ColorMaskConfig::LumaRange { min: 64, max: 192 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorMaskArgs {
                        src: (&src).into(),
                        dst: &mut mask_dst,
                    })?;
                    checksum =
                        checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "adjust_color" => {
            let mut op = ColorAdjust::new(ColorAdjustConfig {
                brightness: 8.0,
                contrast: 1.05,
                saturation: 1.0,
                hue_degrees: 0.0,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorAdjustArgs { frame: &mut frame })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "bayer_to_luma" => {
            let mut op = BayerToLuma::new();
            let dst = luma_dst.as_mut().ok_or(EidosError::UnsupportedFormat {
                fourcc: row.output_format,
            })?;
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorToLumaArgs {
                        src: (&src).into(),
                        dst: &mut *dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "bayer_demosaic_to_rgb" | "bayer_demosaic_bilinear_3x3_to_rgb" => {
            let algorithm = if row.operation == "bayer_demosaic_bilinear_3x3_to_rgb" {
                BayerDemosaicAlgorithm::Bilinear3x3
            } else {
                BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3
            };
            let mut op = BayerDemosaicToRgb::new_with_algorithm(algorithm);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "channel_swap" => {
            let mut op = ChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "in_place_channel_swap" => {
            let mut op = InPlaceChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorAdjustArgs { frame: &mut frame })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "alpha_premultiply" => {
            let mut op = AlphaPremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorAdjustArgs { frame: &mut frame })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "alpha_unpremultiply" => {
            let mut op = AlphaUnpremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorAdjustArgs { frame: &mut frame })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_hsv" => {
            let mut op = RgbToHsvFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "hsv_to_rgb" => {
            let mut op = HsvToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_ycbcr" => {
            let mut op = RgbToYcbcrFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "ycbcr_to_rgb" => {
            let mut op = YcbcrToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_lab" => {
            let mut op = RgbToLabFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "lab_to_rgb" => {
            let mut op = LabToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_hls" => {
            let mut op = RgbToHlsFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "hls_to_rgb" => {
            let mut op = HlsToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_xyz" => {
            let mut op = RgbToXyzFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "xyz_to_rgb" => {
            let mut op = XyzToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "rgb_to_luv" => {
            let mut op = RgbToLuvFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "luv_to_rgb" => {
            let mut op = LuvToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "yuv_to_rgb" => {
            let mut op = YuvToRgbFrame::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(YuvToRgbArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        config: YuvToRgbConfig::default(),
                    })?;
                    checksum = checksum.saturating_add(dst.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "histogram_color" => {
            let mut op = ColorHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let result = op.calculate(ColorHistogramArgs { src: (&src).into() })?;
                    checksum = checksum.saturating_add(result.channels[0][0] as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "joint_histogram" => {
            let mut op = JointHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
            let mut bins = vec![0u32; JointHistogram::BIN_COUNT];
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let result =
                        op.calculate_into(JointHistogramArgs { src: (&src).into() }, &mut bins)?;
                    checksum = checksum.saturating_add(result.bins.len() as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.metrics().counters.scratch_high_water_bytes;
            operation_metrics = Some(op.metrics().clone());
        }
        "measure_color_stats" => {
            let mut op = ColorStats::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let result = op.calculate(ColorStatsArgs { src: (&src).into() })?;
                    checksum = checksum.saturating_add(result.count);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.metrics().counters.scratch_high_water_bytes;
            operation_metrics = Some(op.metrics().clone());
        }
        "measure_color_percentiles" => {
            let mut op = ColorPercentileStats::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let result = op.calculate(ColorStatsArgs { src: (&src).into() })?;
                    checksum = checksum.saturating_add(result.p50[0] as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "apply_mask" => {
            let mut op = MaskApplicator::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ApplyMaskArgs {
                        frame: &mut frame,
                        mask: &mask,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "merge_masks" => {
            let masks = [&mask, &mask_b];
            let mut op = MergeMasks::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MergeMasksArgs {
                        masks: &masks,
                        dst: &mut mask_dst,
                    })?;
                    checksum =
                        checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = masks.len().saturating_mul(size_of::<usize>());
            operation_metrics = Some(op.metrics().clone());
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "color operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        scratch_high_water_bytes,
        0,
    )
}
