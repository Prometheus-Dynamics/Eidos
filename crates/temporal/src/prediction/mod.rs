use crate::{
    ObservationPoint, ObservationVelocity, PredictedObservation, PredictionConfig, PredictionError,
    PredictionMode, StructuredObservation,
};

pub fn predict_observation(
    history: &[StructuredObservation],
    config: PredictionConfig,
) -> Result<PredictedObservation, PredictionError> {
    let mut prediction = PredictedObservation::default();
    predict_observation_into(history, config, &mut prediction)?;
    Ok(prediction)
}

pub fn predict_observation_into(
    history: &[StructuredObservation],
    config: PredictionConfig,
    prediction: &mut PredictedObservation,
) -> Result<(), PredictionError> {
    let config = normalized_prediction_config(config);
    let result = match config.mode {
        PredictionMode::ConstantPosition => predict_constant_position_into(history, prediction),
        PredictionMode::ConstantVelocity => {
            predict_constant_velocity_into(history, config, prediction)
        }
    };
    if result.is_err() {
        prediction.observation.id = 0;
        prediction.observation.confidence = 0.0;
        prediction.observation.points.clear();
        prediction.velocities.clear();
    }
    result
}

pub fn kalman_filter_decision() -> PredictionError {
    PredictionError::KalmanFilterNotSelected
}

fn predict_constant_position_into(
    history: &[StructuredObservation],
    prediction: &mut PredictedObservation,
) -> Result<(), PredictionError> {
    let observation = history.last().ok_or(PredictionError::EmptyHistory)?;
    prediction_set_observation(
        prediction,
        observation.id,
        observation.confidence,
        &observation.points,
    );
    prediction.velocities.clear();
    prediction
        .velocities
        .resize(observation.points.len(), ObservationVelocity::default());
    Ok(())
}

fn predict_constant_velocity_into(
    history: &[StructuredObservation],
    config: PredictionConfig,
    prediction: &mut PredictedObservation,
) -> Result<(), PredictionError> {
    if history.is_empty() {
        return Err(PredictionError::EmptyHistory);
    }
    if history.len() == 1 {
        return predict_constant_position_into(history, prediction);
    }
    let previous = &history[history.len() - 2];
    let current = &history[history.len() - 1];
    if previous.id != current.id {
        return Err(PredictionError::MismatchedObservationIds);
    }
    if previous.points.len() != current.points.len() {
        return Err(PredictionError::MismatchedPointCount);
    }
    prediction.observation.id = current.id;
    prediction.observation.confidence = current.confidence;
    prediction.observation.points.clear();
    prediction.observation.points.reserve(current.points.len());
    prediction.velocities.clear();
    prediction.velocities.reserve(current.points.len());
    for (previous, current) in previous.points.iter().zip(&current.points) {
        let velocity = ObservationVelocity {
            dx: (current.x - previous.x) * config.velocity_damping,
            dy: (current.y - previous.y) * config.velocity_damping,
        };
        prediction.observation.points.push(ObservationPoint {
            x: current.x + velocity.dx * config.horizon_frames,
            y: current.y + velocity.dy * config.horizon_frames,
        });
        prediction.velocities.push(velocity);
    }
    Ok(())
}

fn prediction_set_observation(
    prediction: &mut PredictedObservation,
    id: u64,
    confidence: f32,
    points: &[ObservationPoint],
) {
    prediction.observation.id = id;
    prediction.observation.confidence = confidence;
    prediction.observation.points.clear();
    prediction.observation.points.extend_from_slice(points);
}

fn normalized_prediction_config(config: PredictionConfig) -> PredictionConfig {
    PredictionConfig {
        mode: config.mode,
        horizon_frames: if config.horizon_frames.is_finite() {
            config.horizon_frames.max(0.0)
        } else {
            0.0
        },
        velocity_damping: if config.velocity_damping.is_finite() {
            config.velocity_damping.clamp(0.0, 1.0)
        } else {
            1.0
        },
    }
}
