use super::*;
use eidos_aruco::{ArucoDetection2d, ArucoDetections, ArucoQuad, PointI, TagPose};

#[test]
fn stable_input_stays_stable() {
    let mut detections = detections_at(7, 10);
    let mut smoother = DetectionSmoother::new(SmoothingConfig {
        alpha: 0.25,
        max_missing_frames: 3,
        ..SmoothingConfig::default()
    });

    smoother.apply(&mut detections);
    smoother.apply(&mut detections);

    assert_eq!(detections.items[0].quad.corners[0], PointI { x: 10, y: 10 });
}

#[test]
fn jittery_input_smooths_corners_in_place() {
    let mut smoother = DetectionSmoother::new(SmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 3,
        ..SmoothingConfig::default()
    });
    let mut first = detections_at(1, 0);
    smoother.apply(&mut first);

    let mut second = detections_at(1, 10);
    smoother.apply(&mut second);

    assert_eq!(second.items[0].quad.corners[0], PointI { x: 5, y: 5 });
    assert_eq!(
        smoother.track(1).expect("track").detection.quad.corners[0],
        PointI { x: 5, y: 5 }
    );
}

#[test]
fn missing_detections_expire_by_config() {
    let mut smoother = DetectionSmoother::new(SmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 1,
        ..SmoothingConfig::default()
    });
    let mut detections = detections_at(1, 0);
    smoother.apply(&mut detections);
    assert!(smoother.track(1).is_some());

    smoother.apply(&mut ArucoDetections::default());
    assert_eq!(smoother.track(1).expect("track").missing_frames, 1);
    smoother.apply(&mut ArucoDetections::default());
    assert!(smoother.track(1).is_none());
}

#[test]
fn detections_are_ordered_by_id() {
    let mut detections = ArucoDetections {
        items: vec![detection_at(5, 0), detection_at(2, 0)],
    };

    DetectionSmoother::new(SmoothingConfig::default()).apply(&mut detections);

    assert_eq!(detections.items[0].id, 2);
    assert_eq!(detections.items[1].id, 5);
}

#[test]
fn caller_can_attach_frame_index_to_tracks() {
    let mut detections = detections_at(1, 0);
    let mut smoother = DetectionSmoother::new(SmoothingConfig::default());

    smoother.apply_for_frame(&mut detections, 42);

    assert_eq!(smoother.track(1).expect("track").last_seen_frame, Some(42));
}

#[test]
fn large_corner_jump_resets_instead_of_smoothing() {
    let mut smoother = DetectionSmoother::new(SmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 3,
        reset_corner_distance: Some(4),
        max_smooth_hamming_distance: None,
    });
    let mut first = detections_at(1, 0);
    smoother.apply(&mut first);

    let mut second = detections_at(1, 20);
    smoother.apply(&mut second);

    assert_eq!(second.items[0].quad.corners[0], PointI { x: 20, y: 20 });
    assert_eq!(
        smoother.track(1).expect("track").detection.quad.corners[0],
        PointI { x: 20, y: 20 }
    );
}

#[test]
fn low_quality_detection_resets_instead_of_smoothing() {
    let mut smoother = DetectionSmoother::new(SmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 3,
        reset_corner_distance: None,
        max_smooth_hamming_distance: Some(1),
    });
    let mut first = detections_at(1, 0);
    smoother.apply(&mut first);

    let mut second = detections_at(1, 10);
    second.items[0].hamming_distance = 2;
    smoother.apply(&mut second);

    assert_eq!(second.items[0].quad.corners[0], PointI { x: 10, y: 10 });
}

#[test]
fn tag_pose_smoothing_interpolates_translation_and_rotation() {
    let previous = TagPose {
        id: 1,
        translation: [0.0, 2.0, 4.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
    };
    let mut current = TagPose {
        id: 1,
        translation: [10.0, 6.0, 8.0],
        rotation: [0.0, 0.0, 1.0, 1.0],
    };

    smooth_tag_pose(
        PoseSmoothingConfig {
            alpha: 0.5,
            normalize_rotation: false,
        },
        &previous,
        &mut current,
    );

    assert_eq!(current.translation, [5.0, 4.0, 6.0]);
    assert_eq!(current.rotation, [0.0, 0.0, 0.5, 1.0]);
}

#[test]
fn rotation_and_generic_pose_observation_smoothing_are_available() {
    let previous = std::f32::consts::PI - 0.1;
    let current = -std::f32::consts::PI + 0.1;
    let smoothed = smooth_rotation_radians(
        RotationSmoothingConfig {
            alpha: 0.5,
            wrap_radians: true,
        },
        previous,
        current,
    );
    assert!(smoothed > std::f32::consts::PI - 0.01);

    let mut smoother = PoseObservationSmoother::new(
        PoseSmoothingConfig {
            alpha: 0.5,
            normalize_rotation: true,
        },
        1,
    );
    let mut first = vec![PoseObservation {
        id: 2,
        position: [0.0, 2.0, 4.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        confidence: 0.2,
    }];
    smoother.apply_for_frame(&mut first, 10);

    let mut second = vec![PoseObservation {
        id: 2,
        position: [10.0, 6.0, 8.0],
        rotation: [0.0, 0.0, 1.0, 1.0],
        confidence: 1.0,
    }];
    smoother.apply_for_frame(&mut second, 11);

    assert_eq!(second[0].position, [5.0, 4.0, 6.0]);
    assert!((second[0].confidence - 0.6).abs() < 1e-6);
    assert_eq!(smoother.track(2).expect("track").last_seen_frame, Some(11));
}

#[test]
fn generic_observation_smoother_smooths_points_and_confidence() {
    let mut smoother = ObservationSmoother::new(ObservationSmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 3,
        reset_point_distance: None,
    });
    let mut first = vec![observation_at(1, &[(0.0, 0.0), (2.0, 2.0)]).with_confidence(0.2)];
    smoother.apply(&mut first);

    let mut second = vec![observation_at(1, &[(10.0, 10.0), (12.0, 12.0)]).with_confidence(1.0)];
    smoother.apply(&mut second);

    assert_eq!(second[0].points[0], ObservationPoint { x: 5.0, y: 5.0 });
    assert_eq!(second[0].points[1], ObservationPoint { x: 7.0, y: 7.0 });
    assert!((second[0].confidence - 0.6).abs() < 1e-6);
    assert_eq!(
        smoother.track(1).expect("track").observation.points[0],
        ObservationPoint { x: 5.0, y: 5.0 }
    );
}

#[test]
fn generic_observation_trait_and_confidence_weighted_smoothing_are_available() {
    let previous = observation_at(7, &[(0.0, 0.0)]).with_confidence(0.2);
    let mut current = observation_at(7, &[(10.0, 10.0)]).with_confidence(0.5);

    let copied = observation_from(&previous);
    assert_eq!(copied.id, 7);
    assert_eq!(copied.points, vec![ObservationPoint { x: 0.0, y: 0.0 }]);

    smooth_confidence_weighted_observation(
        ConfidenceWeightedSmoothingConfig {
            alpha: 1.0,
            min_confidence_weight: 0.0,
        },
        &previous,
        &mut current,
    );

    assert_eq!(current.points[0], ObservationPoint { x: 5.0, y: 5.0 });
    assert!((current.confidence - 0.35).abs() < 1e-6);
}

#[test]
fn generic_observation_smoother_handles_quad_like_observations() {
    let mut smoother = ObservationSmoother::new(ObservationSmoothingConfig {
        alpha: 0.25,
        max_missing_frames: 3,
        reset_point_distance: None,
    });
    let mut first = vec![observation_at(
        2,
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
    )];
    smoother.apply(&mut first);

    let mut second = vec![observation_at(
        2,
        &[(4.0, 4.0), (8.0, 4.0), (8.0, 8.0), (4.0, 8.0)],
    )];
    smoother.apply(&mut second);

    assert_eq!(second[0].points[0], ObservationPoint { x: 1.0, y: 1.0 });
    assert_eq!(second[0].points[3], ObservationPoint { x: 1.0, y: 5.0 });
}

#[test]
fn generic_observation_tracks_age_and_expire() {
    let mut smoother = ObservationSmoother::new(ObservationSmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 1,
        reset_point_distance: None,
    });
    let mut observations = vec![observation_at(1, &[(0.0, 0.0)])];
    smoother.apply(&mut observations);
    assert!(smoother.track(1).is_some());

    smoother.apply(&mut Vec::new());
    assert_eq!(smoother.track(1).expect("track").missing_frames, 1);
    smoother.apply(&mut Vec::new());
    assert!(smoother.track(1).is_none());
}

#[test]
fn generic_observations_are_ordered_and_frame_indexed() {
    let mut observations = vec![
        observation_at(9, &[(0.0, 0.0)]),
        observation_at(3, &[(0.0, 0.0)]),
    ];
    let mut smoother = ObservationSmoother::new(ObservationSmoothingConfig::default());

    smoother.apply_for_frame(&mut observations, 77);

    assert_eq!(observations[0].id, 3);
    assert_eq!(observations[1].id, 9);
    assert_eq!(smoother.track(3).expect("track").last_seen_frame, Some(77));
}

#[test]
fn generic_observation_smoother_resets_large_jumps_and_shape_changes() {
    let mut smoother = ObservationSmoother::new(ObservationSmoothingConfig {
        alpha: 0.5,
        max_missing_frames: 3,
        reset_point_distance: Some(4.0),
    });
    let mut first = vec![observation_at(1, &[(0.0, 0.0), (1.0, 1.0)])];
    smoother.apply(&mut first);

    let mut jump = vec![observation_at(1, &[(20.0, 20.0), (21.0, 21.0)])];
    smoother.apply(&mut jump);
    assert_eq!(jump[0].points[0], ObservationPoint { x: 20.0, y: 20.0 });

    let mut shape_change = vec![observation_at(1, &[(30.0, 30.0)])];
    smoother.apply(&mut shape_change);
    assert_eq!(
        shape_change[0].points[0],
        ObservationPoint { x: 30.0, y: 30.0 }
    );
}

#[test]
fn track_stabilizer_promotes_tentative_tracks_to_confirmed() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig {
        min_confirmed_observations: 2,
        max_missing_frames: 3,
        quality_decay: 0.5,
        association_gate: TrackAssociationGate::default(),
    });
    let observations = vec![observation_at(1, &[(0.0, 0.0)]).with_confidence(0.9)];

    let tracks = stabilizer.update(&observations);
    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Tentative);
    assert_eq!(tracks[0].hit_frames, 1);

    let tracks = stabilizer.update(&observations);
    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Confirmed);
    assert_eq!(tracks[0].age_frames, 2);
    assert_eq!(tracks[0].hit_frames, 2);
    assert_eq!(stabilizer.track(1).expect("track").quality, 0.9);
}

#[test]
fn track_stabilizer_marks_missing_tracks_lost_and_expires_them() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig {
        min_confirmed_observations: 1,
        max_missing_frames: 1,
        quality_decay: 0.5,
        association_gate: TrackAssociationGate::default(),
    });
    stabilizer.update(&[observation_at(1, &[(0.0, 0.0)]).with_confidence(0.8)]);

    let tracks = stabilizer.update(&[]);
    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Lost);
    assert_eq!(tracks[0].missing_frames, 1);
    assert!((tracks[0].quality - 0.4).abs() < 1e-6);

    let tracks = stabilizer.update(&[]);
    assert!(tracks.is_empty());
    assert!(stabilizer.track(1).is_none());
}

#[test]
fn track_stabilizer_keeps_sorted_output_and_frame_indices() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig::default());
    let observations = vec![
        observation_at(9, &[(0.0, 0.0)]),
        observation_at(3, &[(0.0, 0.0)]),
    ];

    let tracks = stabilizer.update_for_frame(&observations, 44);

    assert_eq!(tracks[0].id, 3);
    assert_eq!(tracks[1].id, 9);
    assert_eq!(tracks[0].first_seen_frame, Some(44));
    assert_eq!(tracks[0].last_seen_frame, Some(44));
}

#[test]
fn track_stabilizer_can_reuse_output_buffer() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig::default());
    let observations = vec![
        observation_at(9, &[(0.0, 0.0)]),
        observation_at(3, &[(0.0, 0.0)]),
    ];
    let mut tracks = Vec::with_capacity(4);
    let original_capacity = tracks.capacity();

    stabilizer.update_for_frame_into(&observations, 44, &mut tracks);

    assert_eq!(tracks.capacity(), original_capacity);
    assert_eq!(tracks[0].id, 3);
    assert_eq!(tracks[1].id, 9);
    assert_eq!(tracks[0].first_seen_frame, Some(44));
    assert_eq!(tracks[0].last_seen_frame, Some(44));

    stabilizer.update_into(&[], &mut tracks);

    assert_eq!(tracks.capacity(), original_capacity);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Lost);
}

#[test]
fn track_stabilizer_association_gate_resets_same_id_track() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig {
        min_confirmed_observations: 2,
        max_missing_frames: 3,
        quality_decay: 0.5,
        association_gate: TrackAssociationGate {
            max_point_distance: Some(4.0),
        },
    });
    stabilizer.update_for_frame(&[observation_at(1, &[(0.0, 0.0)])], 10);
    stabilizer.update_for_frame(&[observation_at(1, &[(1.0, 1.0)])], 11);
    assert_eq!(
        stabilizer.track(1).expect("track").lifecycle,
        TrackLifecycle::Confirmed
    );

    let tracks = stabilizer.update_for_frame(&[observation_at(1, &[(20.0, 20.0)])], 12);

    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Tentative);
    assert_eq!(tracks[0].age_frames, 1);
    assert_eq!(tracks[0].hit_frames, 1);
    assert_eq!(tracks[0].first_seen_frame, Some(12));
}

#[test]
fn track_stabilizer_resets_same_id_track_when_observation_shape_changes() {
    let mut stabilizer = TrackStabilizer::new(TrackStabilizationConfig {
        min_confirmed_observations: 2,
        max_missing_frames: 3,
        quality_decay: 0.5,
        association_gate: TrackAssociationGate {
            max_point_distance: Some(4.0),
        },
    });
    stabilizer.update_for_frame(&[observation_at(1, &[(0.0, 0.0), (2.0, 2.0)])], 10);
    stabilizer.update_for_frame(&[observation_at(1, &[(1.0, 1.0), (3.0, 3.0)])], 11);
    assert_eq!(
        stabilizer.track(1).expect("track").lifecycle,
        TrackLifecycle::Confirmed
    );

    let tracks = stabilizer.update_for_frame(&[observation_at(1, &[(5.0, 5.0)])], 12);

    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].lifecycle, TrackLifecycle::Tentative);
    assert_eq!(tracks[0].age_frames, 1);
    assert_eq!(tracks[0].hit_frames, 1);
    assert_eq!(
        tracks[0].observation.points,
        vec![ObservationPoint { x: 5.0, y: 5.0 }]
    );
    assert_eq!(tracks[0].first_seen_frame, Some(12));
    assert_eq!(tracks[0].last_seen_frame, Some(12));
}

#[test]
fn track_stabilizer_normalizes_config() {
    let stabilizer = TrackStabilizer::new(TrackStabilizationConfig {
        min_confirmed_observations: 0,
        max_missing_frames: 2,
        quality_decay: 2.0,
        association_gate: TrackAssociationGate {
            max_point_distance: Some(-1.0),
        },
    });

    assert_eq!(stabilizer.config().min_confirmed_observations, 1);
    assert_eq!(stabilizer.config().quality_decay, 1.0);
    assert_eq!(
        stabilizer.config().association_gate.max_point_distance,
        Some(0.0)
    );
}

#[test]
fn observation_consensus_promotes_after_min_votes() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 3,
        min_votes: 2,
        trim_fraction: 0.0,
        outlier_distance: None,
    });

    let result = consensus.update(&[observation_at(1, &[(0.0, 0.0)]).with_confidence(0.5)]);
    assert!(result.accepted.is_empty());
    assert_eq!(
        result.rejected[0].reason,
        ConsensusRejectReason::InsufficientVotes
    );

    let result = consensus.update(&[observation_at(1, &[(2.0, 4.0)]).with_confidence(1.0)]);
    assert_eq!(result.accepted.len(), 1);
    assert_eq!(
        result.accepted[0].points[0],
        ObservationPoint { x: 1.0, y: 2.0 }
    );
    assert!((result.accepted[0].confidence - 0.75).abs() < 1e-6);
}

#[test]
fn observation_consensus_keeps_sliding_window_and_sorted_output() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 2,
        min_votes: 1,
        trim_fraction: 0.0,
        outlier_distance: None,
    });

    consensus.update(&[observation_at(2, &[(0.0, 0.0)])]);
    consensus.update(&[observation_at(1, &[(10.0, 0.0)])]);
    let result = consensus.update(&[observation_at(3, &[(20.0, 0.0)])]);

    assert_eq!(consensus.frame_count(), 2);
    assert_eq!(
        result
            .accepted
            .iter()
            .map(|observation| observation.id)
            .collect::<Vec<_>>(),
        vec![1, 3]
    );
}

#[test]
fn observation_consensus_reuses_frame_buffers_for_video_windows() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 2,
        min_votes: 1,
        trim_fraction: 0.0,
        outlier_distance: None,
    });

    consensus.update(&[
        observation_at(1, &[(0.0, 0.0)]),
        observation_at(2, &[(2.0, 0.0)]),
    ]);
    consensus.update(&[observation_at(1, &[(1.0, 0.0)])]);
    let initial_capacity = consensus.retained_observation_capacity();

    consensus.update(&[observation_at(3, &[(3.0, 0.0)])]);
    consensus.update(&[observation_at(4, &[(4.0, 0.0)])]);

    assert_eq!(consensus.frame_count(), 2);
    assert_eq!(consensus.retained_frame_buffer_count(), 2);
    assert_eq!(consensus.retained_observation_capacity(), initial_capacity);
    consensus.reset();
    assert_eq!(consensus.frame_count(), 0);
    assert_eq!(consensus.retained_frame_buffer_count(), 2);
    assert_eq!(consensus.retained_observation_capacity(), initial_capacity);
}

#[test]
fn observation_consensus_can_reuse_result_buffers() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 2,
        min_votes: 1,
        trim_fraction: 0.0,
        outlier_distance: None,
    });
    let mut result = ConsensusResult {
        accepted: Vec::with_capacity(4),
        rejected: Vec::with_capacity(4),
    };
    let accepted_capacity = result.accepted.capacity();
    let rejected_capacity = result.rejected.capacity();

    consensus.update_into(
        &[
            observation_at(2, &[(2.0, 0.0)]),
            observation_at(1, &[(1.0, 0.0)]),
        ],
        &mut result,
    );

    assert_eq!(result.accepted.capacity(), accepted_capacity);
    assert_eq!(result.rejected.capacity(), rejected_capacity);
    assert_eq!(
        result
            .accepted
            .iter()
            .map(|observation| observation.id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );

    consensus.evaluate_into(&mut result);

    assert_eq!(result.accepted.capacity(), accepted_capacity);
    assert_eq!(result.rejected.capacity(), rejected_capacity);
    assert_eq!(result.accepted.len(), 2);
}

#[test]
fn observation_consensus_reused_result_clears_stale_accepts_and_rejections() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 2,
        min_votes: 2,
        trim_fraction: 0.0,
        outlier_distance: None,
    });
    let mut result = ConsensusResult {
        accepted: Vec::with_capacity(2),
        rejected: Vec::with_capacity(2),
    };
    let accepted_capacity = result.accepted.capacity();
    let rejected_capacity = result.rejected.capacity();

    consensus.update_into(&[observation_at(1, &[(0.0, 0.0)])], &mut result);

    assert!(result.accepted.is_empty());
    assert_eq!(result.rejected.len(), 1);
    assert_eq!(
        result.rejected[0].reason,
        ConsensusRejectReason::InsufficientVotes
    );

    consensus.update_into(&[observation_at(1, &[(2.0, 4.0)])], &mut result);

    assert_eq!(result.accepted.len(), 1);
    assert_eq!(
        result.accepted[0].points[0],
        ObservationPoint { x: 1.0, y: 2.0 }
    );
    assert!(result.rejected.is_empty());
    assert_eq!(result.accepted.capacity(), accepted_capacity);
    assert_eq!(result.rejected.capacity(), rejected_capacity);

    consensus.update_into(&[], &mut result);

    assert!(result.accepted.is_empty());
    assert_eq!(result.rejected.len(), 1);
    assert_eq!(result.rejected[0].id, 1);
    assert_eq!(
        result.rejected[0].reason,
        ConsensusRejectReason::InsufficientVotes
    );
    assert_eq!(result.accepted.capacity(), accepted_capacity);
    assert_eq!(result.rejected.capacity(), rejected_capacity);
}

#[test]
fn observation_consensus_uses_trimmed_mean_fusion() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 4,
        min_votes: 4,
        trim_fraction: 0.25,
        outlier_distance: None,
    });

    consensus.update(&[observation_at(1, &[(0.0, 0.0)])]);
    consensus.update(&[observation_at(1, &[(10.0, 10.0)])]);
    consensus.update(&[observation_at(1, &[(20.0, 20.0)])]);
    let result = consensus.update(&[observation_at(1, &[(100.0, 100.0)])]);

    assert_eq!(
        result.accepted[0].points[0],
        ObservationPoint { x: 15.0, y: 15.0 }
    );
}

#[test]
fn observation_consensus_rejects_outliers_and_mismatched_shapes() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 3,
        min_votes: 3,
        trim_fraction: 0.0,
        outlier_distance: Some(5.0),
    });

    consensus.update(&[observation_at(1, &[(0.0, 0.0)])]);
    consensus.update(&[observation_at(1, &[(1.0, 1.0)])]);
    let result = consensus.update(&[observation_at(1, &[(50.0, 50.0)])]);
    assert!(result.accepted.is_empty());
    assert_eq!(
        result.rejected[0].reason,
        ConsensusRejectReason::OutlierRejected
    );

    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 2,
        min_votes: 2,
        trim_fraction: 0.0,
        outlier_distance: None,
    });
    consensus.update(&[observation_at(1, &[(0.0, 0.0)])]);
    let result = consensus.update(&[observation_at(1, &[(1.0, 1.0), (2.0, 2.0)])]);
    assert!(result.accepted.is_empty());
    assert_eq!(
        result.rejected[0].reason,
        ConsensusRejectReason::MismatchedPointCount
    );
}

#[test]
fn observation_consensus_normalizes_config_and_resets() {
    let mut consensus = ObservationConsensus::new(ConsensusConfig {
        window_frames: 0,
        min_votes: 99,
        trim_fraction: 0.9,
        outlier_distance: Some(-1.0),
    });

    assert_eq!(consensus.config().window_frames, 1);
    assert_eq!(consensus.config().min_votes, 1);
    assert_eq!(consensus.config().trim_fraction, 0.49);
    assert_eq!(consensus.config().outlier_distance, Some(0.0));

    consensus.update(&[observation_at(1, &[(0.0, 0.0)])]);
    assert_eq!(consensus.frame_count(), 1);
    consensus.reset();
    assert_eq!(consensus.frame_count(), 0);
}

#[test]
fn prediction_constant_position_returns_latest_observation() {
    let history = vec![
        observation_at(1, &[(0.0, 0.0)]),
        observation_at(1, &[(10.0, 20.0)]).with_confidence(0.7),
    ];

    let predicted = predict_observation(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantPosition,
            ..PredictionConfig::default()
        },
    )
    .expect("prediction");

    assert_eq!(predicted.observation, history[1]);
    assert_eq!(
        predicted.velocities,
        vec![ObservationVelocity { dx: 0.0, dy: 0.0 }]
    );
}

#[test]
fn prediction_constant_velocity_projects_points_forward() {
    let history = vec![
        observation_at(1, &[(0.0, 1.0), (4.0, 5.0)]),
        observation_at(1, &[(2.0, 4.0), (8.0, 11.0)]).with_confidence(0.8),
    ];

    let predicted = predict_observation(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantVelocity,
            horizon_frames: 2.0,
            velocity_damping: 0.5,
        },
    )
    .expect("prediction");

    assert_eq!(
        predicted.velocities,
        vec![
            ObservationVelocity { dx: 1.0, dy: 1.5 },
            ObservationVelocity { dx: 2.0, dy: 3.0 },
        ]
    );
    assert_eq!(
        predicted.observation.points,
        vec![
            ObservationPoint { x: 4.0, y: 7.0 },
            ObservationPoint { x: 12.0, y: 17.0 },
        ]
    );
    assert_eq!(predicted.observation.confidence, 0.8);
}

#[test]
fn prediction_can_reuse_output_buffers() {
    let history = vec![
        observation_at(1, &[(0.0, 1.0), (4.0, 5.0)]),
        observation_at(1, &[(2.0, 4.0), (8.0, 11.0)]).with_confidence(0.8),
    ];
    let mut predicted = PredictedObservation {
        observation: StructuredObservation {
            id: 0,
            points: Vec::with_capacity(4),
            confidence: 0.0,
        },
        velocities: Vec::with_capacity(4),
    };
    let point_capacity = predicted.observation.points.capacity();
    let velocity_capacity = predicted.velocities.capacity();

    predict_observation_into(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantVelocity,
            horizon_frames: 2.0,
            velocity_damping: 0.5,
        },
        &mut predicted,
    )
    .expect("prediction");

    assert_eq!(predicted.observation.points.capacity(), point_capacity);
    assert_eq!(predicted.velocities.capacity(), velocity_capacity);
    assert_eq!(
        predicted.observation.points,
        vec![
            ObservationPoint { x: 4.0, y: 7.0 },
            ObservationPoint { x: 12.0, y: 17.0 },
        ]
    );

    predict_observation_into(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantPosition,
            ..PredictionConfig::default()
        },
        &mut predicted,
    )
    .expect("prediction");

    assert_eq!(predicted.observation.points.capacity(), point_capacity);
    assert_eq!(predicted.velocities.capacity(), velocity_capacity);
    assert_eq!(predicted.observation, history[1]);
    assert_eq!(
        predicted.velocities,
        vec![
            ObservationVelocity::default(),
            ObservationVelocity::default(),
        ]
    );
}

#[test]
fn prediction_error_clears_reused_output_without_reallocating() {
    let history = vec![
        observation_at(1, &[(0.0, 0.0)]),
        observation_at(2, &[(1.0, 1.0)]),
    ];
    let mut predicted = PredictedObservation {
        observation: StructuredObservation {
            id: 99,
            points: vec![
                ObservationPoint { x: 8.0, y: 9.0 },
                ObservationPoint { x: 10.0, y: 11.0 },
            ],
            confidence: 0.5,
        },
        velocities: vec![
            ObservationVelocity { dx: 1.0, dy: 2.0 },
            ObservationVelocity { dx: 3.0, dy: 4.0 },
        ],
    };
    let point_capacity = predicted.observation.points.capacity();
    let velocity_capacity = predicted.velocities.capacity();

    let err = predict_observation_into(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantVelocity,
            ..PredictionConfig::default()
        },
        &mut predicted,
    )
    .expect_err("mismatched ids should fail");

    assert_eq!(err, PredictionError::MismatchedObservationIds);
    assert_eq!(predicted.observation.id, 0);
    assert_eq!(predicted.observation.confidence, 0.0);
    assert!(predicted.observation.points.is_empty());
    assert!(predicted.velocities.is_empty());
    assert_eq!(predicted.observation.points.capacity(), point_capacity);
    assert_eq!(predicted.velocities.capacity(), velocity_capacity);
}

#[test]
fn prediction_normalizes_horizon_and_damping() {
    let history = vec![
        observation_at(1, &[(0.0, 0.0)]),
        observation_at(1, &[(10.0, 10.0)]),
    ];

    let predicted = predict_observation(
        &history,
        PredictionConfig {
            mode: PredictionMode::ConstantVelocity,
            horizon_frames: f32::NAN,
            velocity_damping: 2.0,
        },
    )
    .expect("prediction");

    assert_eq!(
        predicted.velocities,
        vec![ObservationVelocity { dx: 10.0, dy: 10.0 }]
    );
    assert_eq!(
        predicted.observation.points,
        vec![ObservationPoint { x: 10.0, y: 10.0 }]
    );
}

#[test]
fn prediction_reports_history_errors_and_kalman_decision() {
    assert_eq!(
        predict_observation(&[], PredictionConfig::default()),
        Err(PredictionError::EmptyHistory)
    );
    assert_eq!(
        predict_observation(
            &[
                observation_at(1, &[(0.0, 0.0)]),
                observation_at(2, &[(1.0, 1.0)])
            ],
            PredictionConfig {
                mode: PredictionMode::ConstantVelocity,
                ..PredictionConfig::default()
            },
        ),
        Err(PredictionError::MismatchedObservationIds)
    );
    assert_eq!(
        predict_observation(
            &[
                observation_at(1, &[(0.0, 0.0)]),
                observation_at(1, &[(1.0, 1.0), (2.0, 2.0)]),
            ],
            PredictionConfig {
                mode: PredictionMode::ConstantVelocity,
                ..PredictionConfig::default()
            },
        ),
        Err(PredictionError::MismatchedPointCount)
    );
    assert_eq!(
        kalman_filter_decision(),
        PredictionError::KalmanFilterNotSelected
    );
}

fn detections_at(id: u32, origin: i32) -> ArucoDetections {
    ArucoDetections {
        items: vec![detection_at(id, origin)],
    }
}

fn detection_at(id: u32, origin: i32) -> ArucoDetection2d {
    ArucoDetection2d {
        id,
        rotation: 0,
        hamming_distance: 0,
        quad: ArucoQuad {
            corners: [
                PointI {
                    x: origin,
                    y: origin,
                },
                PointI {
                    x: origin + 1,
                    y: origin,
                },
                PointI {
                    x: origin + 1,
                    y: origin + 1,
                },
                PointI {
                    x: origin,
                    y: origin + 1,
                },
            ],
        },
    }
}

fn observation_at(id: u64, points: &[(f32, f32)]) -> StructuredObservation {
    StructuredObservation::new(
        id,
        points
            .iter()
            .map(|&(x, y)| ObservationPoint { x, y })
            .collect(),
    )
}
