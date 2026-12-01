use super::*;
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
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            let mask = op.apply_with_output(ThresholdOutputArgs {
                src: (&src).into(),
                output: eidos_mask::MaskOutput::Borrowed(&mut dst),
            })?;
            let width = match mask {
                eidos_mask::MaskOutputResult::Borrowed(mask) => mask.as_frame().descriptor().width,
                eidos_mask::MaskOutputResult::Allocated(mask) => mask.as_frame().descriptor().width,
            };
            checksum = checksum.saturating_add(width as u64);
        }
        Ok(())
    })?;
    finish_report(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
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
    let mut retained_buffer_bytes = 0usize;
    let operation_metrics;

    match row.operation {
        "threshold_otsu" => {
            let mut op = OtsuThreshold::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })? as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "threshold_triangle" => {
            let mut op = TriangleThreshold::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })? as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "threshold_adaptive_mean" => {
            let mut op = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_adaptive_mean_radius8" => {
            let mut op = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 8,
                offset: 5,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_adaptive_gaussian" => {
            let mut op = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_bradley_roth" => {
            let mut op = BradleyRothThreshold::new(BradleyRothThresholdConfig {
                radius: 8,
                sensitivity_milli: 150,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_hysteresis" => {
            let mut op = HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_sauvola" => {
            let mut op = SauvolaThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: 200,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_niblack" => {
            let mut op = NiblackThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: -200,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_integral_sauvola" => {
            let mut op = IntegralSauvolaThreshold::new(LocalThresholdConfig {
                radius: 8,
                k_milli: 200,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_integral_niblack" => {
            let mut op = IntegralNiblackThreshold::new(LocalThresholdConfig {
                radius: 8,
                k_milli: -200,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "threshold_mean_sauvola_cascade" => {
            let mut op = MeanSauvolaCascadeThreshold::new(MeanSauvolaCascadeThresholdConfig {
                radius: 3,
                mean_offset: 5,
                sauvola_k_milli: 200,
                confidence_margin: 4,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(ThresholdArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "invert" => {
            let mut op = InvertMask::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(InvertMaskArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "apply_luma_arithmetic" => {
            let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(32),
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(GrayscaleArithmeticArgs {
                        lhs: (&src).into(),
                        rhs: (&src_b).into(),
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "combine" => {
            let mut op =
                MaskCombine::new(MaskCombineOp::Or).with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskCombineArgs {
                        lhs: &mask,
                        rhs: &mask_b,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "morphology" => {
            let mut op = Morphology::new(MorphologyConfig {
                op: MorphologyOp::Open,
                radius: 1,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MorphologyArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
        }
        "morphology_erode_rect_radius2" | "morphology_dilate_rect_radius2" => {
            let morph_op = match row.operation {
                "morphology_erode_rect_radius2" => MorphologyOp::Erode,
                "morphology_dilate_rect_radius2" => MorphologyOp::Dilate,
                _ => unreachable!("morphology operation filter matched unknown op"),
            };
            let mut op = Morphology::new(MorphologyConfig {
                op: morph_op,
                radius: 2,
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MorphologyArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            retained_buffer_bytes = op.scratch_capacity_bytes();
            operation_metrics = Some(op.metrics().clone());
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
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(HitOrMissArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "reconstruct_morphology" => {
            let mut op = MorphologicalReconstruction::new(Connectivity::Four);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MorphologicalReconstructionArgs {
                        marker: &mask,
                        mask: &mask_b,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "connected_components"
        | "component_stats_run_length"
        | "component_stats_block2x2_run_length"
        | "component_stats_quad_like_candidates"
        | "component_stats_run_length_release_workspace" => {
            let mut op = if row.operation == "component_stats_block2x2_run_length" {
                ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::Block2x2RunLength)
            } else {
                ConnectedComponents::new()
            };
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let components = if row.operation == "component_stats_block2x2_run_length" {
                        op.apply_block2x2_run_length_without_label_image(ConnectedComponentsArgs {
                            mask: &mask,
                        })?
                    } else {
                        op.apply_without_label_image(ConnectedComponentsArgs { mask: &mask })?
                    };
                    let count = if row.operation == "component_stats_quad_like_candidates" {
                        components
                            .items
                            .iter()
                            .filter(|component| is_quad_like_component_candidate(**component))
                            .count()
                    } else {
                        components.items.len()
                    };
                    checksum = checksum.saturating_add(count as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
            if row.operation == "component_stats_run_length_release_workspace" {
                let components = op.take_components_and_release_retained_workspace();
                checksum = checksum.saturating_add(components.items.len() as u64);
            }
            retained_buffer_bytes = op.retained_workspace_capacity_bytes();
        }
        "downscale" => {
            let mut op = MaskDownscale::new(MaskDownscaleConfig { factor: 2 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskDownscaleArgs {
                        src: &mask,
                        dst: &mut downscale_dst,
                    })?;
                    checksum =
                        checksum.saturating_add(downscale_dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "fill_holes" => {
            let mut op = HoleFill::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "clear_border" => {
            let mut op = BorderClear::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "flood_fill_seeded" => {
            let mut op = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 });
            crate::case::counted(|| -> Result<(), EidosError> {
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
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "flood_fill_luma_tolerance" => {
            let mut op = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
                tolerance: 8,
                output: FloodFillOutputMode::Mask,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(LumaFloodFillArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        seed_x: size.width / 2,
                        seed_y: size.height / 2,
                    })? as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "distance_transform"
        | "distance_transform_cityblock"
        | "distance_transform_chessboard"
        | "distance_transform_l2"
        | "distance_transform_signed_l2_bias128" => {
            let mut op = DistanceTransform::new();
            let metric = match row.operation {
                "distance_transform" | "distance_transform_cityblock" => DistanceMetric::L1,
                "distance_transform_chessboard" => DistanceMetric::Chessboard,
                "distance_transform_l2" => DistanceMetric::L2,
                "distance_transform_signed_l2_bias128" => DistanceMetric::SignedL2Bias128,
                _ => unreachable!("distance transform operation filter matched unknown metric"),
            };
            crate::case::counted(|| -> Result<(), EidosError> {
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
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
            if row.operation == "distance_transform_signed_l2_bias128" {
                retained_buffer_bytes =
                    retained_buffer_bytes.saturating_add(op.retained_temp_capacity_bytes());
            }
        }
        "remove_small_noise" => {
            let mut op = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 16 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "remove_small_holes" => {
            let mut op = RemoveSmallHoles::new(AreaCleanupConfig { max_area: 16 });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "prepare_watershed" => {
            let mut op = WatershedPrep::new(WatershedPrepConfig::exact_l2(3));
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(DistanceTransformArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            set_scratch_diagnostics(
                op.scratch_diagnostics(),
                &mut scratch_high_water_bytes,
                &mut retained_buffer_bytes,
            );
        }
        "filter_majority" => {
            let mut op = MajorityFilter::new(NeighborhoodConfig {
                radius: 1,
                threshold: 5,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "prune_sparse" => {
            let mut op = SparsePruner::new(NeighborhoodConfig {
                radius: 1,
                threshold: 2,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "skeletonize" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::iterative_morphology())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MorphologyArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "skeletonize_zhang_suen" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MorphologyArgs {
                        src: &mask,
                        dst: &mut dst,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "gate_by_gradient" => {
            let mut op = GradientGate::new(GradientGateConfig {
                radius: 1,
                min_gradient: 8,
            });
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(GradientGateArgs {
                        mask: &mut dst,
                        gray: (&src).into(),
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "copy" => {
            let mut op = MaskCopy::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskCopyArgs {
                        src: &mask,
                        dst: &mut dst,
                        roi: None,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "fill" => {
            let mut op = MaskFill::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MaskFillArgs {
                        mask: &mut dst,
                        value: 255,
                        roi: None,
                    })?;
                    checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        "apply_sparse" => {
            let mut op = MaskSparseApply::new();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(op.apply(MaskSparseApplyArgs {
                        src: &mask,
                        dst: &mut dst,
                        value: 255,
                    })? as u64);
                }
                Ok(())
            })?;
            operation_metrics = Some(op.metrics().clone());
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!("mask operation `{}` has no benchmark runner", row.operation),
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

fn set_scratch_diagnostics(
    diagnostics: eidos_scratch::ScratchDiagnostics,
    scratch_high_water_bytes: &mut usize,
    retained_buffer_bytes: &mut usize,
) {
    *scratch_high_water_bytes = diagnostics.peak_capacity_bytes;
    *retained_buffer_bytes = (*retained_buffer_bytes).max(diagnostics.capacity_bytes);
}

fn is_quad_like_component_candidate(component: eidos_mask::Component) -> bool {
    const MIN_AREA: u32 = 64;
    const MIN_SIDE: u32 = 8;
    const MAX_ASPECT_NUM: u32 = 3;
    const MAX_ASPECT_DEN: u32 = 1;

    let width = component.width();
    let height = component.height();
    if component.area < MIN_AREA || width < MIN_SIDE || height < MIN_SIDE {
        return false;
    }
    let long = width.max(height);
    let short = width.min(height).max(1);
    long.saturating_mul(MAX_ASPECT_DEN) <= short.saturating_mul(MAX_ASPECT_NUM)
}
