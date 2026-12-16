use super::*;
pub(crate) fn run_sampling_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let source = luma_source(&src, LumaPolicy::PreferNative)?;
    let sample_size = eidos_sampling::SampleSize {
        width: size.width as usize,
        height: size.height as usize,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;

    let operation_metrics = match row.operation {
        "sample_grid" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let points = eidos_sampling::sample_grid_cell_centers(grid)?;
            let mut samples = vec![0u8; points.len()];
            let mut op =
                eidos_sampling::LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.sample_points_bilinear(
                        eidos_sampling::BorderMode::Clamp,
                        source,
                        &points,
                        &mut samples,
                    )?;
                    for sample in &samples {
                        checksum = checksum.saturating_add(u64::from(*sample));
                    }
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "sample_grid_direct" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let mut samples = vec![0u8; grid.cells_x * grid.cells_y];
            let mut op =
                eidos_sampling::LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.sample_centers(
                        eidos_sampling::BorderMode::Clamp,
                        source,
                        grid,
                        eidos_sampling::InterpolationKernel::Bilinear,
                        &mut samples,
                    )?;
                    checksum = checksum.saturating_add(samples[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "sample_homography_grid_direct" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let homography = [[1.0, 0.02, 0.25], [0.01, 1.0, 0.5], [0.00002, 0.00001, 1.0]];
            let mut samples = vec![0u8; grid.cells_x * grid.cells_y];
            let mut op =
                eidos_sampling::LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.sample_homography_centers(
                        eidos_sampling::BorderMode::Clamp,
                        source,
                        homography,
                        grid,
                        eidos_sampling::InterpolationKernel::Bilinear,
                        &mut samples,
                    )?;
                    checksum = checksum.saturating_add(samples[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "sample_cell_grid_direct" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let cell = eidos_sampling::SampleSize {
                width: grid.step_x.round().max(1.0) as usize,
                height: grid.step_y.round().max(1.0) as usize,
            };
            let mut samples = vec![0u8; grid.cells_x * grid.cells_y];
            let mut op =
                eidos_sampling::LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.sample_cells(
                        eidos_sampling::CellSamplerMode::Mean,
                        eidos_sampling::BorderMode::Clamp,
                        source,
                        grid,
                        cell,
                        &mut samples,
                    )?;
                    checksum = checksum.saturating_add(samples[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "extract_patch" => {
            let patch = eidos_sampling::SampleSize {
                width: 32.min(sample_size.width.max(1)),
                height: 32.min(sample_size.height.max(1)),
            };
            let mut dst = vec![0u8; patch.width * patch.height];
            let mut op = eidos_sampling::LumaPatchExtractor::new()
                .with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.fill(
                        eidos_sampling::BorderMode::Clamp,
                        source,
                        eidos_sampling::PatchOrigin { x: 0, y: 0 },
                        patch,
                        &mut dst,
                    )?;
                    checksum = checksum.saturating_add(dst[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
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
            let mut op =
                eidos_sampling::LumaRemapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.remap_nearest(eidos_sampling::BorderMode::Clamp, source, &map, &mut dst)?;
                    checksum = checksum.saturating_add(dst[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        "sample_remap_linear" => {
            let map = (0..sample_size.height)
                .flat_map(|y| {
                    (0..sample_size.width).map(move |x| eidos_sampling::RemapPoint {
                        x: x as f32 + 0.5,
                        y: y as f32 + 0.5,
                    })
                })
                .collect::<Vec<_>>();
            let map =
                eidos_sampling::DenseRemapMap::new(sample_size.width, sample_size.height, map)?;
            let mut dst = vec![0u8; sample_size.width * sample_size.height];
            let mut op =
                eidos_sampling::LumaRemapper::new().with_metrics_level(CvMetricsLevel::Summary);
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    op.remap_bilinear(eidos_sampling::BorderMode::Clamp, source, &map, &mut dst)?;
                    checksum = checksum.saturating_add(dst[0] as u64);
                }
                Ok(())
            })?;
            Some(op.metrics().clone())
        }
        _ => return missing_runner("sampling", row.operation),
    };
    finish_report_with_optional_metrics_and_memory(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        operation_metrics,
        0,
        0,
    )
}
