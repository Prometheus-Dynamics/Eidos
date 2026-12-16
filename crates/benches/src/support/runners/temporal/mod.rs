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
            // Sixteen tags, so that smoothing them outweighs what the report
            // around the call costs from one run to the next. Made here, not
            // above: the heap they leave moves the other cases' counts.
            let tag = detections.items[0];
            detections.items = (1..=16)
                .map(|id| eidos_aruco::ArucoDetection2d { id, ..tag })
                .collect();
            let mut op =
                eidos_temporal::DetectionSmoother::new(eidos_temporal::SmoothingConfig::default());
            crate::case::counted(|| {
                for i in 0..iterations {
                    op.apply_for_frame(&mut detections, i);
                    // The smoothed values are the result: without a reader the
                    // whole call can be optimized away.
                    std::hint::black_box((&mut op, &mut detections));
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
                    // The smoothed values are the result: without a reader the
                    // whole call can be optimized away.
                    std::hint::black_box((&mut op, &mut observations));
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
                    // The smoothed values are the result: without a reader the
                    // whole call can be optimized away.
                    std::hint::black_box((&mut op, &mut poses));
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
