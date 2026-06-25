use super::*;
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
        "sample_grid_direct" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let mut samples = vec![0u8; grid.cells_x * grid.cells_y];
            for _ in 0..iterations {
                eidos_sampling::sample_grid_luma_centers_into(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    grid,
                    eidos_sampling::InterpolationKernel::Bilinear,
                    &mut samples,
                )?;
                checksum = checksum.saturating_add(samples[0] as u64);
            }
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
            for _ in 0..iterations {
                eidos_sampling::sample_homography_grid_luma_centers_into(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    homography,
                    grid,
                    eidos_sampling::InterpolationKernel::Bilinear,
                    &mut samples,
                )?;
                checksum = checksum.saturating_add(samples[0] as u64);
            }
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
            for _ in 0..iterations {
                eidos_sampling::sample_cell_grid_luma_into(
                    eidos_sampling::CellSamplerMode::Mean,
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    grid,
                    cell,
                    &mut samples,
                )?;
                checksum = checksum.saturating_add(samples[0] as u64);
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
            for _ in 0..iterations {
                eidos_sampling::fill_luma_remap_bilinear(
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
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
