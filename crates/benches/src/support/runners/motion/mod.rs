use super::*;
pub(crate) fn run_frame_difference_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = match row.operation {
        "absolute_difference" | "scene_change" => build_inverted_frame(size, row.input_format)?,
        _ => build_frame(size, row.input_format)?,
    };
    let mut dst = build_motion_mask(size, row.output_format)?;
    let mut op = FrameDifference::new(FrameDifferenceConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    crate::case::counted(|| -> Result<(), EidosError> {
        for _ in 0..iterations {
            op.apply(FrameDifferenceArgs {
                prev: (&prev).into(),
                current: (&current).into(),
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

pub(crate) fn run_motion_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = match row.operation {
        "absolute_difference" | "scene_change" => build_inverted_frame(size, row.input_format)?,
        _ => build_frame(size, row.input_format)?,
    };
    let motion_input_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        FourCc::R8
    };
    let motion_output_format = if MASK_NATIVE.contains(&row.output_format) {
        row.output_format
    } else {
        FourCc::R8
    };
    let motion_input = build_motion_mask(size, motion_input_format)?;
    let mut motion_output = build_motion_mask(size, motion_output_format)?;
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
    let scratch_high_water_bytes = 0usize;

    let operation_metrics = match row.operation {
        "absolute_difference" => {
            let mut op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(AbsoluteDifferenceArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        dst: &mut heatmap,
                    })?;
                    checksum =
                        checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "threshold_difference" => {
            let mut op = ThresholdDifference::new(ThresholdDifferenceConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(FrameDifferenceArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        dst: &mut motion_output,
                    })?;
                    checksum =
                        checksum.saturating_add(motion_output.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "trail_motion" => {
            let mut op = MotionTrail::new(MotionTrailConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(MotionTrailArgs {
                        mask: &motion_input,
                        heatmap: &mut heatmap,
                    })?;
                    checksum =
                        checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "heat_map_fade" => {
            let mut op = HeatMapFade::new(HeatMapFadeConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(HeatMapFadeArgs {
                        heatmap: &mut heatmap,
                    })?;
                    checksum =
                        checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "highlight_motion" => {
            let mut op = MotionHighlighter::new(HighlightMotionConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(HighlightMotionArgs {
                        frame: &mut frame,
                        mask: &mask,
                    })?;
                    checksum = checksum.saturating_add(frame.descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "running_average_background" => {
            let mut op = RunningAverageBackground::new(RunningAverageBackgroundConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RunningAverageBackgroundArgs {
                        frame: (&current).into(),
                        dst: &mut motion_output,
                    })?;
                    checksum =
                        checksum.saturating_add(motion_output.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "running_variance_background" => {
            let mut op = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(RunningVarianceBackgroundArgs {
                        frame: (&current).into(),
                        dst: &mut motion_output,
                    })?;
                    checksum =
                        checksum.saturating_add(motion_output.as_frame().descriptor().width as u64);
                }
                Ok(())
            })?;
            return finish_report(
                BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
                op.metrics(),
            );
        }
        "sparse_lucas_kanade" => {
            let mut op = SparseLucasKanadePlanner::new(SparseLucasKanadeConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let plan = op.plan(SparseLucasKanadeArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        points: &points,
                    })?;
                    checksum = checksum.saturating_add(plan.point_count as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "dense_block_matching" => {
            let mut op = DenseBlockMatchingPlanner::new(DenseBlockMatchingConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let plan = op.plan(&prev, &current)?;
                    checksum = checksum.saturating_add(plan.grid_width as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "extract_regions" => {
            let mut op = MotionRegionExtractor::new().with_metrics_level(CvMetricsLevel::Summary);
            let mut regions = Components::default();
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.apply(&motion_input, &mut regions)?;
                    checksum = checksum.saturating_add(regions.items.len() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "scene_change" => {
            let mut op = SceneChangeScorer::new(SceneChangeConfig {
                mode: SceneChangeMode::SumOnly,
                ..SceneChangeConfig::default()
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    let score = op.score(&prev, &current)?;
                    checksum = checksum.saturating_add(score.mean_abs_delta.to_bits() as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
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
    };

    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        scratch_high_water_bytes,
        0,
    )
}
