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
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        op.evaluate(&objects, &images, calibration)
                            .map(|r| r.residuals.len() as u64)
                            .unwrap_or(0),
                    );
                }
            });
        }
        "calibrate_camera" => {
            crate::case::counted(|| {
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
            });
        }
        "undistort_map" => {
            crate::case::counted(|| {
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
            });
        }
        "estimate_pose" => {
            let pairs = synthetic_planar_pairs();
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        eidos_calibration::estimate_planar_pnp(
                            &pairs,
                            eidos_calibration::PlanarPnpConfig::default(),
                        )
                        .is_some() as u64,
                    );
                }
            });
        }
        "solve_stereo" => {
            // A side-by-side pair 10 cm apart with a small relative turn.
            let mut right_from_left = eidos_calibration::se3_identity();
            right_from_left.rotation =
                eidos_calibration::rodrigues_to_matrix(eidos_calibration::RodriguesVector {
                    x: 0.01,
                    y: -0.02,
                    z: 0.005,
                });
            right_from_left.translation.x = -0.1;
            let model = eidos_calibration::StereoCameraModel::new(
                calibration,
                calibration,
                right_from_left,
            );
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum = checksum.saturating_add(
                        eidos_calibration::stereo_rectify(
                            &model,
                            (size.width, size.height),
                            eidos_calibration::StereoRectifyConfig::default(),
                        )
                        .map(|r| r.p2.m[0][3].to_bits())
                        .unwrap_or(0),
                    );
                }
            });
        }
        _ => return missing_runner("calibration", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
