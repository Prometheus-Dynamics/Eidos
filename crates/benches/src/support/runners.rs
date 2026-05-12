use super::*;
pub(crate) fn run_support_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    match (row.crate_name, row.operation) {
        ("mask", "threshold") => run_threshold_row(row, size, iterations),
        ("mask", _) => run_mask_catalog_row(row, size, iterations),
        ("filter", "blur_box") => run_box_blur_row(row, size, iterations),
        ("filter", _) => run_filter_catalog_row(row, size, iterations),
        ("color", "convert_to_luma") => run_color_to_luma_row(row, size, iterations),
        ("color", _) => run_color_catalog_row(row, size, iterations),
        ("motion", "difference") => run_frame_difference_row(row, size, iterations),
        ("motion", _) => run_motion_catalog_row(row, size, iterations),
        ("geometry", "resize_nearest") => run_nearest_resize_row(row, size, iterations),
        ("geometry", _) => run_geometry_catalog_row(row, size, iterations),
        ("contour", "connected_component_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "connected_component_external_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "raster_boundary_scan") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_external_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_ccomp_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", _) => run_contour_analysis_catalog_row(row, size, iterations),
        ("draw", _) => run_draw_catalog_row(row, size, iterations),
        ("aruco", _) => run_aruco_catalog_row(row, size, iterations),
        ("detectors", _) => run_detector_catalog_row(row, size, iterations),
        ("sampling", _) => run_sampling_catalog_row(row, size, iterations),
        ("calibration", _) => run_calibration_catalog_row(row, size, iterations),
        ("temporal", _) => run_temporal_catalog_row(row, size, iterations),
        _ => Err(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "support matrix row has no benchmark runner".to_owned(),
        }),
    }
}

pub(crate) fn run_threshold_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_mask_frame(size, row.output_format)?;
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let mask = op.apply_with_output(ThresholdOutputArgs {
            src: &src,
            output: eidos_mask::MaskOutput::Borrowed(&mut dst),
        })?;
        let width = match mask {
            eidos_mask::MaskOutputResult::Borrowed(mask) => mask.as_frame().descriptor().width,
            eidos_mask::MaskOutputResult::Allocated(mask) => mask.as_frame().descriptor().width,
        };
        checksum = checksum.saturating_add(width as u64);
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

pub(crate) fn run_mask_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let src_b = build_frame(size, row.input_format)?;
    let mask_input_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        row.output_format
    };
    let mask = build_mask_frame(size, mask_input_format)?;
    let mask_b = build_mask_frame(size, mask_input_format)?;
    let mut dst = build_mask_frame(size, row.output_format)?;
    let downscale_size = BenchFrameSize {
        width: size.width.saturating_div(2).max(1),
        height: size.height.saturating_div(2).max(1),
    };
    let mut downscale_dst = build_mask_frame(downscale_size, row.output_format)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "threshold_otsu" => {
            let mut op = OtsuThreshold::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })? as u64);
            }
        }
        "threshold_triangle" => {
            let mut op = TriangleThreshold::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })? as u64);
            }
        }
        "threshold_adaptive_mean" => {
            let mut op = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_adaptive_gaussian" => {
            let mut op = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_hysteresis" => {
            let mut op = HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_sauvola" => {
            let mut op = SauvolaThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: 200,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_niblack" => {
            let mut op = NiblackThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: -200,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "invert" => {
            let mut op = InvertMask::new();
            for _ in 0..iterations {
                op.apply(InvertMaskArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "apply_luma_arithmetic" => {
            let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(32),
            });
            for _ in 0..iterations {
                op.apply(GrayscaleArithmeticArgs {
                    lhs: &src,
                    rhs: &src_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "combine" => {
            let mut op = MaskCombine::new(MaskCombineOp::Or);
            for _ in 0..iterations {
                op.apply(MaskCombineArgs {
                    lhs: &mask,
                    rhs: &mask_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "morphology" => {
            let mut op = Morphology::new(MorphologyConfig {
                op: MorphologyOp::Open,
                radius: 1,
            });
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "hit_or_miss" => {
            let kernel = HitOrMissKernel::new(
                3,
                3,
                1,
                1,
                vec![
                    HitOrMissValue::Any,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Any,
                    HitOrMissValue::Background,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Background,
                    HitOrMissValue::Any,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Any,
                ],
            );
            let mut op = HitOrMiss::new(kernel);
            for _ in 0..iterations {
                op.apply(HitOrMissArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "reconstruct_morphology" => {
            let mut op = MorphologicalReconstruction::new(Connectivity::Four);
            for _ in 0..iterations {
                op.apply(MorphologicalReconstructionArgs {
                    marker: &mask,
                    mask: &mask_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "connected_components" => {
            let mut op = ConnectedComponents::new();
            for _ in 0..iterations {
                let components = op.apply(ConnectedComponentsArgs { mask: &mask })?;
                checksum = checksum.saturating_add(components.items.len() as u64);
            }
        }
        "downscale" => {
            let mut op = MaskDownscale::new(MaskDownscaleConfig { factor: 2 });
            for _ in 0..iterations {
                op.apply(MaskDownscaleArgs {
                    src: &mask,
                    dst: &mut downscale_dst,
                })?;
                checksum =
                    checksum.saturating_add(downscale_dst.as_frame().descriptor().width as u64);
            }
        }
        "fill_holes" => {
            let mut op = HoleFill::new();
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "clear_border" => {
            let mut op = BorderClear::new();
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "flood_fill_seeded" => {
            let mut op = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply_output(
                    FloodFillOutputMode::Mask,
                    FloodFillOutputArgs {
                        src: &mask,
                        dst: &mut dst,
                        seed_x: size.width / 2,
                        seed_y: size.height / 2,
                    },
                )? as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "flood_fill_luma_tolerance" => {
            let mut op = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
                tolerance: 8,
                output: FloodFillOutputMode::Mask,
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(LumaFloodFillArgs {
                    src: &src,
                    dst: &mut dst,
                    seed_x: size.width / 2,
                    seed_y: size.height / 2,
                })? as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "distance_transform" | "distance_transform_chessboard" | "distance_transform_l2" => {
            let mut op = DistanceTransform::new();
            let metric = match row.operation {
                "distance_transform" => DistanceMetric::L1,
                "distance_transform_chessboard" => DistanceMetric::Chessboard,
                "distance_transform_l2" => DistanceMetric::L2,
                _ => unreachable!("distance transform operation filter matched unknown metric"),
            };
            for _ in 0..iterations {
                op.apply_metric(
                    metric,
                    DistanceTransformArgs {
                        src: &mask,
                        dst: &mut dst,
                    },
                )?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "remove_small_noise" => {
            let mut op = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 16 });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "remove_small_holes" => {
            let mut op = RemoveSmallHoles::new(AreaCleanupConfig { max_area: 16 });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "prepare_watershed" => {
            let mut op = WatershedPrep::new(WatershedPrepConfig::exact_l2(3));
            for _ in 0..iterations {
                op.apply(DistanceTransformArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "filter_majority" => {
            let mut op = MajorityFilter::new(NeighborhoodConfig {
                radius: 1,
                threshold: 5,
            });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "prune_sparse" => {
            let mut op = SparsePruner::new(NeighborhoodConfig {
                radius: 1,
                threshold: 2,
            });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "skeletonize" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::iterative_morphology());
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "skeletonize_zhang_suen" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "gate_by_gradient" => {
            let mut op = GradientGate::new(GradientGateConfig {
                radius: 1,
                min_gradient: 8,
            });
            for _ in 0..iterations {
                op.apply(GradientGateArgs {
                    mask: &mut dst,
                    gray: &src,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "copy" => {
            let mut op = MaskCopy::new();
            for _ in 0..iterations {
                op.apply(MaskCopyArgs {
                    src: &mask,
                    dst: &mut dst,
                    roi: None,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "fill" => {
            let mut op = MaskFill::new();
            for _ in 0..iterations {
                op.apply(MaskFillArgs {
                    mask: &mut dst,
                    value: 255,
                    roi: None,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "apply_sparse" => {
            let mut op = MaskSparseApply::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(MaskSparseApplyArgs {
                    src: &mask,
                    dst: &mut dst,
                    value: 255,
                })? as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!("mask operation `{}` has no benchmark runner", row.operation),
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
            scratch_high_water_bytes = op.scratch_capacity_pixels();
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
    for _ in 0..iterations {
        op.apply(ColorToLumaArgs {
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

    match row.operation {
        "threshold_color" => {
            let mut op = ColorMask::new(ColorMaskConfig::LumaRange { min: 64, max: 192 });
            for _ in 0..iterations {
                op.apply(ColorMaskArgs {
                    src: &src,
                    dst: &mut mask_dst,
                })?;
                checksum = checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
            }
        }
        "adjust_color" => {
            let mut op = ColorAdjust::new(ColorAdjustConfig {
                brightness: 8.0,
                contrast: 1.05,
                saturation: 1.0,
                hue_degrees: 0.0,
            });
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "bayer_to_luma" => {
            let mut op = BayerToLuma::new();
            let dst = luma_dst.as_mut().ok_or(EidosError::UnsupportedFormat {
                fourcc: row.output_format,
            })?;
            for _ in 0..iterations {
                op.apply(ColorToLumaArgs {
                    src: &src,
                    dst: &mut *dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "bayer_demosaic_to_rgb" | "bayer_demosaic_bilinear_3x3_to_rgb" => {
            let algorithm = if row.operation == "bayer_demosaic_bilinear_3x3_to_rgb" {
                BayerDemosaicAlgorithm::Bilinear3x3
            } else {
                BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3
            };
            let mut op = BayerDemosaicToRgb::new_with_algorithm(algorithm);
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "channel_swap" => {
            let mut op = ChannelSwap::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "in_place_channel_swap" => {
            let mut op = InPlaceChannelSwap::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "alpha_premultiply" => {
            let mut op = AlphaPremultiply::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "alpha_unpremultiply" => {
            let mut op = AlphaUnpremultiply::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "rgb_to_hsv" => {
            let mut op = RgbToHsvFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "hsv_to_rgb" => {
            let mut op = HsvToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "rgb_to_ycbcr" => {
            let mut op = RgbToYcbcrFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "ycbcr_to_rgb" => {
            let mut op = YcbcrToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "rgb_to_lab" => {
            let mut op = RgbToLabFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "lab_to_rgb" => {
            let mut op = LabToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "histogram_color" => {
            let mut op = ColorHistogram::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorHistogramArgs { src: &src })?;
                checksum = checksum.saturating_add(result.channels[0][0] as u64);
            }
        }
        "joint_histogram" => {
            let mut op = JointHistogram::new();
            for _ in 0..iterations {
                let result = op.calculate(JointHistogramArgs { src: &src })?;
                checksum = checksum.saturating_add(result.bins.len() as u64);
            }
            scratch_high_water_bytes = 256usize
                .saturating_mul(256)
                .saturating_mul(size_of::<u32>());
        }
        "measure_color_stats" => {
            let mut op = ColorStats::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorStatsArgs { src: &src })?;
                checksum = checksum.saturating_add(result.count);
            }
        }
        "measure_color_percentiles" => {
            let mut op = ColorPercentileStats::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorStatsArgs { src: &src })?;
                checksum = checksum.saturating_add(result.p50[0] as u64);
            }
        }
        "apply_mask" => {
            let mut op = MaskApplicator::new();
            for _ in 0..iterations {
                op.apply(ApplyMaskArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "merge_masks" => {
            let masks = [&mask, &mask_b];
            let mut op = MergeMasks::new();
            for _ in 0..iterations {
                op.apply(MergeMasksArgs {
                    masks: &masks,
                    dst: &mut mask_dst,
                })?;
                checksum = checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = masks.len().saturating_mul(size_of::<usize>());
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

pub(crate) fn run_frame_difference_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = build_frame(size, row.input_format)?;
    let mut dst = build_motion_mask(size, row.output_format)?;
    let mut op = FrameDifference::new(FrameDifferenceConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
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

pub(crate) fn run_motion_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = build_frame(size, row.input_format)?;
    let mut motion = build_motion_mask(size, FourCc::R8)?;
    let heatmap_format = if HEATMAP_NATIVE.contains(&row.output_format) {
        row.output_format
    } else {
        FourCc::R8
    };
    let mut heatmap = build_heatmap_frame(size, heatmap_format)?;
    let mut frame = build_frame(size, row.input_format)?;
    let mask_input_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        FourCc::R8
    };
    let mask = build_mask_frame(size, mask_input_format)?;
    let points = [
        MotionPoint { x: 1.0, y: 1.0 },
        MotionPoint {
            x: (size.width.saturating_sub(2)) as f32,
            y: (size.height.saturating_sub(2)) as f32,
        },
    ];
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "absolute_difference" => {
            let mut op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative);
            for _ in 0..iterations {
                op.apply(AbsoluteDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "threshold_difference" => {
            let mut op = ThresholdDifference::new(ThresholdDifferenceConfig::default());
            for _ in 0..iterations {
                op.apply(FrameDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "trail_motion" => {
            let mut op = MotionTrail::new(MotionTrailConfig::default());
            for _ in 0..iterations {
                op.apply(MotionTrailArgs {
                    mask: &motion,
                    heatmap: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "heat_map_fade" => {
            let mut op = HeatMapFade::new(HeatMapFadeConfig::default());
            for _ in 0..iterations {
                op.apply(HeatMapFadeArgs {
                    heatmap: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "highlight_motion" => {
            let mut op = MotionHighlighter::new(HighlightMotionConfig::default());
            for _ in 0..iterations {
                op.apply(HighlightMotionArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "running_average_background" => {
            let mut op = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());
            for _ in 0..iterations {
                op.apply(RunningAverageBackgroundArgs {
                    frame: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
        }
        "running_variance_background" => {
            let mut op = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());
            for _ in 0..iterations {
                op.apply(RunningVarianceBackgroundArgs {
                    frame: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
        }
        "sparse_lucas_kanade" => {
            for _ in 0..iterations {
                let plan = plan_sparse_lucas_kanade(
                    SparseLucasKanadeArgs {
                        prev: &prev,
                        current: &current,
                        points: &points,
                    },
                    SparseLucasKanadeConfig::default(),
                )?;
                checksum = checksum.saturating_add(plan.point_count as u64);
            }
        }
        "dense_block_matching" => {
            for _ in 0..iterations {
                let plan = plan_dense_block_matching(
                    &prev,
                    &current,
                    DenseBlockMatchingConfig::default(),
                )?;
                checksum = checksum.saturating_add(plan.grid_width as u64);
            }
        }
        "extract_regions" => {
            for _ in 0..iterations {
                let regions = motion_regions(&motion)?;
                checksum = checksum.saturating_add(regions.items.len() as u64);
            }
        }
        "scene_change" => {
            let config = SceneChangeConfig {
                mode: SceneChangeMode::SumOnly,
                ..SceneChangeConfig::default()
            };
            for _ in 0..iterations {
                let score = score_scene_change(&prev, &current, config)?;
                checksum = checksum.saturating_add(score.mean_abs_delta.to_bits() as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "motion operation `{}` has no benchmark runner",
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

pub(crate) fn run_nearest_resize_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let dst_size = BenchFrameSize {
        width: size.width.saturating_div(2).max(1),
        height: size.height.saturating_div(2).max(1),
    };
    let mut dst = build_frame(dst_size, row.output_format)?;
    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(ResizeArgs {
            src: &src,
            dst: &mut dst,
            interpolation: Interpolation::Nearest,
        })?;
        checksum = checksum.saturating_add(dst.descriptor().width as u64);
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

pub(crate) fn run_geometry_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_frame(size, row.output_format)?;
    let map = RemapGrid::from_affine(size.width, size.height, AffineTransform::IDENTITY)?;
    let rect = RectI {
        x: 0,
        y: 0,
        width: size.width,
        height: size.height,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;

    match row.operation {
        "rotate" => {
            let mut op = FrameRotator::new();
            for _ in 0..iterations {
                op.apply(RotateArgs {
                    src: &src,
                    dst: &mut dst,
                    rotation: Rotation::Rotate180,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "flip" => {
            let mut op = FrameFlipper::new();
            for _ in 0..iterations {
                op.apply(FlipArgs {
                    src: &src,
                    dst: &mut dst,
                    axis: FlipAxis::Horizontal,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "crop" => {
            let mut op = FrameCropper::new();
            for _ in 0..iterations {
                op.apply(CropArgs {
                    src: &src,
                    dst: &mut dst,
                    rect,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "remap" => {
            let mut op = Remapper::new();
            for _ in 0..iterations {
                op.apply(RemapArgs {
                    src: &src,
                    dst: &mut dst,
                    map: &map.points,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_identity_copy" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::IDENTITY,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_translation_nearest" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::translation(1.0, 1.0),
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "geometry operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_connected_component_boundaries_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mask = build_mask_frame(size, row.input_format)?;
    let config = eidos_contour::ContourFinderConfig {
        external_only: row.operation == "connected_component_external_boundaries",
        algorithm: match row.operation {
            "raster_boundary_scan" => ContourTraceAlgorithm::RasterBoundaryScan,
            "suzuki_abe_external_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing
            }
            "suzuki_abe_ccomp_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
            }
            _ => ContourTraceAlgorithm::ConnectedComponentBoundary,
        },
        ..eidos_contour::ContourFinderConfig::default()
    };
    let mut op = ContourFinder::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let contours = op.apply(ContourFinderArgs { mask: &mask })?;
        checksum = checksum.saturating_add(contours.items.len() as u64);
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

pub(crate) fn run_draw_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mut frame = build_frame(size, row.input_format)?;
    let mask = build_mask_frame(size, FourCc::R8)?;
    let contours = synthetic_contours(size);
    let detections = synthetic_aruco_detections();
    let components = synthetic_components();
    let heatmap = build_heatmap_frame(size, FourCc::R8)?;
    let labels = vec![1u32; size.width as usize * size.height as usize];
    let overlay = build_frame(size, row.input_format)?;
    let calibration = synthetic_calibration(size);
    let flow = synthetic_flow_observations();
    let primitives = synthetic_draw_primitives(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "draw_primitives" => {
            let mut op = eidos_draw::PrimitiveDrawer::new(eidos_draw::DrawConfig::default());
            for _ in 0..iterations {
                op.apply(eidos_draw::DrawArgs {
                    frame: &mut frame,
                    primitives: &primitives,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "overlay_mask" => {
            let mut op = eidos_draw::MaskOverlay::new(
                eidos_core::Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 128,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::MaskOverlayArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "draw_contours" => {
            let mut op = eidos_draw::ContourDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::ContourDrawArgs {
                    frame: &mut frame,
                    contours: &contours,
                })?;
                checksum = checksum.saturating_add(contours.items.len() as u64);
            }
        }
        "draw_detections" => {
            let mut op = eidos_draw::DetectionDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::DetectionDrawArgs {
                    frame: &mut frame,
                    detections: &detections,
                })?;
                checksum = checksum.saturating_add(detections.items.len() as u64);
            }
        }
        "draw_component_labels" => {
            let mut op = eidos_draw::ComponentLabelDrawer::new(
                eidos_draw::ComponentLabelStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_draw::ComponentLabelDrawArgs {
                        frame: &mut frame,
                        components: &components,
                    })?
                    .len() as u64,
                );
            }
        }
        "draw_pose_axes" => {
            let mut op = eidos_draw::PoseAxesDrawer::new(
                eidos_draw::PoseAxesStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::PoseAxesDrawArgs {
                    frame: &mut frame,
                    pose: synthetic_device_pose(),
                    calibration,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().height as u64);
            }
        }
        "draw_flow_vectors" => {
            let mut op = eidos_draw::FlowVectorDrawer::new(
                eidos_draw::FlowVectorStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::FlowVectorDrawArgs {
                    frame: &mut frame,
                    observations: &flow,
                })?;
                checksum = checksum.saturating_add(flow.len() as u64);
            }
        }
        "draw_heat_map" => {
            let mut op = eidos_draw::HeatMapDrawer::new(
                eidos_draw::HeatMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::HeatMapDrawArgs {
                    frame: &mut frame,
                    heatmap: &heatmap,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "draw_label_map" => {
            let mut op = eidos_draw::LabelMapDrawer::new(
                eidos_draw::LabelMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::LabelMapDrawArgs {
                    frame: &mut frame,
                    labels: eidos_draw::LabelMapView {
                        labels: &labels,
                        width: size.width,
                        height: size.height,
                    },
                })?;
                checksum = checksum.saturating_add(labels.len() as u64);
            }
        }
        "overlay_frame" => {
            let mut op = eidos_draw::FrameOverlay::new(eidos_draw::DrawConfig::default());
            let src = eidos_core::OverlayFrame::try_from_frame(overlay)?;
            for _ in 0..iterations {
                op.apply(eidos_draw::FrameOverlayArgs {
                    src: &src,
                    dst: &mut frame,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        _ => return missing_runner("draw", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_contour_analysis_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let contours = synthetic_contours(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "measure_contours" => {
            let mut op = eidos_contour::ContourMeasurer::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).items.len() as u64);
            }
        }
        "filter_contours" => {
            let mut op = eidos_contour::ContourFilter::new(eidos_contour::ContourFilterConfig {
                min_points: Some(4),
                min_width: Some(2),
                min_height: Some(2),
                ..eidos_contour::ContourFilterConfig::default()
            });
            for _ in 0..iterations {
                let mut mutable_contours = contours.clone();
                op.apply(&mut mutable_contours);
                checksum = checksum.saturating_add(mutable_contours.items.len() as u64);
            }
        }
        "select_largest_contour" => {
            let mut op =
                eidos_contour::LargestContour::new(eidos_contour::LargestContourMetric::Area);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).is_some() as u64);
            }
        }
        "rank_contours" => {
            let mut op = eidos_contour::ContourRanker::new(eidos_contour::ContourRankConfig {
                metric: eidos_contour::LargestContourMetric::Area,
                limit: Some(16),
                ..eidos_contour::ContourRankConfig::default()
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).indices.len() as u64);
            }
        }
        "analyze_contours" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::analyze_contour(contour).point_count as u64);
                }
            }
        }
        "convex_hull" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::convex_hull(contour).points.len() as u64);
                }
            }
        }
        "convexity_defects" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::convexity_defects(contour).items.len() as u64,
                    );
                }
            }
        }
        "enclosing_circle" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::enclosing_circle(contour)
                            .map(|circle| circle.radius as u64)
                            .unwrap_or(0),
                    );
                }
            }
        }
        "simplify_contours" => {
            let mut op =
                eidos_contour::ContourSimplifier::new(eidos_contour::SimplifyConfig::default());
            for _ in 0..iterations {
                let mut mutable_contours = contours.clone();
                op.apply(&mut mutable_contours);
                checksum = checksum.saturating_add(
                    mutable_contours
                        .items
                        .iter()
                        .map(|contour| contour.points.len() as u64)
                        .sum(),
                );
            }
        }
        "extract_quads" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::quad_candidate(contour).is_some() as u64);
                }
            }
        }
        "shape_matching" => {
            let reference = &contours.items[0];
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::match_contour_shapes(
                            reference,
                            contour,
                            eidos_contour::ShapeMatchMetric::HuI2,
                        )
                        .score
                        .to_bits(),
                    );
                }
            }
        }
        _ => return missing_runner("contour", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_sampling_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let source = luma_source(&src, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let sample_size = eidos_sampling::SampleSize {
        width: size.width as usize,
        height: size.height as usize,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "sample_grid" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let points = eidos_sampling::sample_grid_cell_centers(grid)?;
            for _ in 0..iterations {
                for point in &points {
                    checksum = checksum.saturating_add(eidos_sampling::sample_luma_bilinear(
                        eidos_sampling::BorderMode::Clamp,
                        rows,
                        sample_size.width,
                        sample_size.height,
                        point.x,
                        point.y,
                    )? as u64);
                }
            }
        }
        "extract_patch" => {
            let patch = eidos_sampling::SampleSize {
                width: 32.min(sample_size.width.max(1)),
                height: 32.min(sample_size.height.max(1)),
            };
            let mut dst = vec![0u8; patch.width * patch.height];
            for _ in 0..iterations {
                eidos_sampling::fill_luma_patch(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    eidos_sampling::PatchOrigin { x: 0, y: 0 },
                    patch,
                    &mut dst,
                )?;
                checksum = checksum.saturating_add(dst[0] as u64);
            }
        }
        "sample_remap" => {
            let map = (0..sample_size.height)
                .flat_map(|y| {
                    (0..sample_size.width).map(move |x| eidos_sampling::RemapPoint {
                        x: x as f32,
                        y: y as f32,
                    })
                })
                .collect::<Vec<_>>();
            let map =
                eidos_sampling::DenseRemapMap::new(sample_size.width, sample_size.height, map)?;
            let mut dst = vec![0u8; sample_size.width * sample_size.height];
            for _ in 0..iterations {
                eidos_sampling::fill_luma_remap_nearest(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    &map,
                    &mut dst,
                )?;
                checksum = checksum.saturating_add(dst[0] as u64);
            }
        }
        _ => return missing_runner("sampling", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_aruco_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let quad = synthetic_aruco_quad(size);
    let quads = eidos_aruco::ArucoQuads {
        items: vec![quad.clone()],
    };
    let dictionary = eidos_aruco::dictionary(eidos_aruco::ArucoDictionaryKind::Aruco4x4_50);
    let grid =
        eidos_aruco::BitGrid::from_marker(dictionary, 0, 0).ok_or(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "synthetic ArUco marker is missing from dictionary".to_owned(),
        })?;
    let detections = synthetic_aruco_detections();
    let calibration = synthetic_calibration(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "sample_bit_grid" => {
            let mut op = eidos_aruco::BitGridSampler::new(eidos_aruco::BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: 128,
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::BitGridSamplerArgs {
                        frame: &frame,
                        quad: &quad,
                    })?
                    .size() as u64,
                );
            }
        }
        "detect_and_decode_quads" => {
            let mut op =
                eidos_aruco::QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::DecodeQuadsArgs {
                        frame: &frame,
                        quads: &quads,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        "decode_quad" => {
            let op = eidos_aruco::QuadDecoder::new(dictionary);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.decode_bits(&grid)
                        .map(|marker| marker.id as u64)
                        .unwrap_or(0),
                );
            }
        }
        "estimate_tag_pose" => {
            let mut op = eidos_aruco::TagPoseEstimator::new(0.1);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::PoseArgs {
                        detections: &detections,
                        calibration: &calibration,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        _ => return missing_runner("aruco", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_detector_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let mut mask = build_mask_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "aruco_mask_prep" => {
            let mut op = eidos_detectors::aruco::ArucoMaskPrep::new(
                eidos_detectors::aruco::ArucoMaskPrepConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_detectors::aruco::ArucoMaskPrepArgs {
                    src: &frame,
                    dst: &mut mask,
                })?;
                checksum = checksum.saturating_add(mask.as_frame().descriptor().width as u64);
            }
        }
        "find_candidate_quads" => {
            let mut op = eidos_detectors::aruco::CandidateQuadFinder::new(
                eidos_detectors::aruco::CandidateQuadFinderConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_detectors::aruco::CandidateQuadFinderArgs { mask: &mask })?
                        .items
                        .len() as u64,
                );
            }
        }
        "detect_aruco" | "run_pipeline" => {
            let mut op = eidos_detectors::aruco::ArucoDetector::new(
                eidos_detectors::aruco::ArucoDetectorConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum
                    .saturating_add(op.apply_with_report(&frame)?.detections.items.len() as u64);
            }
        }
        _ => return missing_runner("detectors", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_calibration_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let calibration = synthetic_calibration(size);
    let (objects, images) = synthetic_calibration_points();
    let views = vec![
        synthetic_calibration_view(),
        synthetic_calibration_view(),
        synthetic_calibration_view(),
    ];
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "solve_fixed_intrinsics" => {
            let mut op = eidos_calibration::FixedIntrinsicsSolver::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.evaluate(&objects, &images, calibration)
                        .map(|r| r.residuals.len() as u64)
                        .unwrap_or(0),
                );
            }
        }
        "solve_camera_calibration" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::solve_camera_calibration(
                        &views,
                        eidos_calibration::CameraCalibrationSolveConfig::default(),
                    )
                    .map(|r| r.report.total_points as u64)
                    .unwrap_or(0),
                );
            }
        }
        "undistort_map" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::generate_undistort_map(
                        size.width.min(256),
                        size.height.min(256),
                        calibration,
                    )
                    .map(|m| m.points.len() as u64)
                    .unwrap_or(0),
                );
            }
        }
        "estimate_pose" => {
            let pairs = synthetic_planar_pairs();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::estimate_planar_pnp(
                        &pairs,
                        eidos_calibration::PlanarPnpConfig::default(),
                    )
                    .is_some() as u64,
                );
            }
        }
        "solve_stereo" => {
            for _ in 0..iterations {
                let model =
                    eidos_calibration::default_stereo_camera_model(calibration, calibration);
                let matrix = eidos_calibration::estimate_fundamental_translation_only(&model);
                checksum = checksum.saturating_add(matrix.m[2][1].to_bits());
            }
        }
        _ => return missing_runner("calibration", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn run_temporal_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mut detections = synthetic_aruco_detections();
    let mut observations = synthetic_observations();
    let mut poses = synthetic_pose_observations();
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "smooth_detections" => {
            let mut op =
                eidos_temporal::DetectionSmoother::new(eidos_temporal::SmoothingConfig::default());
            for i in 0..iterations {
                op.apply_for_frame(&mut detections, i);
                checksum = checksum.saturating_add(detections.items.len() as u64);
            }
        }
        "smooth_observations" => {
            let mut op = eidos_temporal::ObservationSmoother::new(
                eidos_temporal::ObservationSmoothingConfig::default(),
            );
            for i in 0..iterations {
                op.apply_for_frame(&mut observations, i);
                checksum = checksum.saturating_add(observations.len() as u64);
            }
        }
        "smooth_pose_observations" => {
            let mut op = eidos_temporal::PoseObservationSmoother::new(
                eidos_temporal::PoseSmoothingConfig::default(),
                5,
            );
            for i in 0..iterations {
                op.apply_for_frame(&mut poses, i);
                checksum = checksum.saturating_add(poses.len() as u64);
            }
        }
        "stabilize_tracks" => {
            let mut op = eidos_temporal::TrackStabilizer::new(
                eidos_temporal::TrackStabilizationConfig::default(),
            );
            for i in 0..iterations {
                checksum =
                    checksum.saturating_add(op.update_for_frame(&observations, i).len() as u64);
            }
        }
        "fuse_observations" => {
            let mut op = eidos_temporal::ObservationConsensus::new(
                eidos_temporal::ConsensusConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.update(&observations).accepted.len() as u64);
            }
        }
        "predict" => {
            let history = observations.clone();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_temporal::predict_observation(
                        &history,
                        eidos_temporal::PredictionConfig::default(),
                    )
                    .map(|p| p.observation.points.len() as u64)
                    .unwrap_or(0),
                );
            }
        }
        _ => return missing_runner("temporal", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

pub(crate) fn finish_report(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    metrics: &CvOperationMetrics,
) -> Result<BenchReport, EidosError> {
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            row.crate_name,
            row.operation,
            format_label(row.input_format),
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: metrics.counters.scratch_high_water_bytes,
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

pub(crate) fn finish_report_with_scratch(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    scratch_high_water_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            row.crate_name,
            row.operation,
            format_label(row.input_format),
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes,
        },
        metrics_enabled: false,
        operation_metrics: None,
    })
}
