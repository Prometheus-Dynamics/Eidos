use super::*;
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
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
