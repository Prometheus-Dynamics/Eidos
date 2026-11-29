use super::*;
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
            crate::case::counted(|| {
                for i in 0..iterations {
                    op.apply_for_frame(&mut detections, i);
                    checksum = checksum.saturating_add(detections.items.len() as u64);
                }
            });
        }
        "smooth_observations" => {
            let mut op = eidos_temporal::ObservationSmoother::new(
                eidos_temporal::ObservationSmoothingConfig::default(),
            );
            crate::case::counted(|| {
                for i in 0..iterations {
                    op.apply_for_frame(&mut observations, i);
                    checksum = checksum.saturating_add(observations.len() as u64);
                }
            });
        }
        "smooth_pose_observations" => {
            let mut op = eidos_temporal::PoseObservationSmoother::new(
                eidos_temporal::PoseSmoothingConfig::default(),
                5,
            );
            crate::case::counted(|| {
                for i in 0..iterations {
                    op.apply_for_frame(&mut poses, i);
                    checksum = checksum.saturating_add(poses.len() as u64);
                }
            });
        }
        "stabilize_tracks" => {
            let mut op = eidos_temporal::TrackStabilizer::new(
                eidos_temporal::TrackStabilizationConfig::default(),
            );
            crate::case::counted(|| {
                for i in 0..iterations {
                    checksum =
                        checksum.saturating_add(op.update_for_frame(&observations, i).len() as u64);
                }
            });
        }
        "fuse_observations" => {
            let mut op = eidos_temporal::ObservationConsensus::new(
                eidos_temporal::ConsensusConfig::default(),
            );
            crate::case::counted(|| {
                for _ in 0..iterations {
                    checksum =
                        checksum.saturating_add(op.update(&observations).accepted.len() as u64);
                }
            });
        }
        "predict" => {
            let history = observations.clone();
            crate::case::counted(|| {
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
            });
        }
        _ => return missing_runner("temporal", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
