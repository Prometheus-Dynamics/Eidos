use super::*;
pub(crate) fn run_calibration_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let calibration = synthetic_calibration(size);
    let (objects, images) = synthetic_calibration_points();
    let views = synthetic_calibration_views(size);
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
        "calibrate_camera" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::calibrate_camera(
                        &views,
                        eidos_calibration::CameraCalibrationConfig::default(),
                    )
                    .map(|fit| fit.poses.len() as u64)
                    .unwrap_or(0),
                );
            }
        }
        "undistort_map" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::UndistortRemap::build(
                        &calibration,
                        (size.width.min(256), size.height.min(256)),
                        (size.width.min(256), size.height.min(256)),
                        eidos_calibration::NewCamera::Same,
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
