use super::*;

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
