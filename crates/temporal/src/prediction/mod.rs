use crate::{
    ObservationPoint, ObservationVelocity, PredictedObservation, PredictionConfig, PredictionError,
    PredictionMode, StructuredObservation,
};

pub fn predict_observation(
    history: &[StructuredObservation],
    config: PredictionConfig,
) -> Result<PredictedObservation, PredictionError> {
    let config = normalized_prediction_config(config);
    match config.mode {
        PredictionMode::ConstantPosition => predict_constant_position(history),
        PredictionMode::ConstantVelocity => predict_constant_velocity(history, config),
    }
}

pub fn kalman_filter_decision() -> PredictionError {
    PredictionError::KalmanFilterNotSelected
}

fn predict_constant_position(
    history: &[StructuredObservation],
) -> Result<PredictedObservation, PredictionError> {
    let observation = history
        .last()
        .cloned()
        .ok_or(PredictionError::EmptyHistory)?;
    Ok(PredictedObservation {
        velocities: vec![ObservationVelocity::default(); observation.points.len()],
        observation,
    })
}

fn predict_constant_velocity(
    history: &[StructuredObservation],
    config: PredictionConfig,
) -> Result<PredictedObservation, PredictionError> {
    if history.is_empty() {
        return Err(PredictionError::EmptyHistory);
    }
    if history.len() == 1 {
        return predict_constant_position(history);
    }
    let previous = &history[history.len() - 2];
    let current = &history[history.len() - 1];
    if previous.id != current.id {
        return Err(PredictionError::MismatchedObservationIds);
    }
    if previous.points.len() != current.points.len() {
        return Err(PredictionError::MismatchedPointCount);
    }
    let velocities: Vec<_> = previous
        .points
        .iter()
        .zip(&current.points)
        .map(|(previous, current)| ObservationVelocity {
            dx: (current.x - previous.x) * config.velocity_damping,
            dy: (current.y - previous.y) * config.velocity_damping,
        })
        .collect();
    let points = current
        .points
        .iter()
        .zip(&velocities)
        .map(|(point, velocity)| ObservationPoint {
            x: point.x + velocity.dx * config.horizon_frames,
            y: point.y + velocity.dy * config.horizon_frames,
        })
        .collect();
    Ok(PredictedObservation {
        observation: StructuredObservation {
            id: current.id,
            points,
            confidence: current.confidence,
        },
        velocities,
    })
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
