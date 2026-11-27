use crate::{
    ConfidenceWeightedSmoothingConfig, ObservationPoint, ObservationSmoother,
    ObservationSmoothingConfig, ObservationTrack, StructuredObservation, TemporalObservation,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl StructuredObservation {
    pub fn new(id: u64, points: Vec<ObservationPoint>) -> Self {
        Self {
            id,
            points,
            confidence: 1.0,
        }
    }

    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence;
        self
    }
}

impl TemporalObservation for StructuredObservation {
    fn observation_id(&self) -> u64 {
        self.id
    }

    fn observation_points(&self) -> &[ObservationPoint] {
        &self.points
    }

    fn observation_confidence(&self) -> f32 {
        self.confidence
    }
}

pub fn observation_from<T: TemporalObservation>(observation: &T) -> StructuredObservation {
    StructuredObservation {
        id: observation.observation_id(),
        points: observation.observation_points().to_vec(),
        confidence: observation.observation_confidence(),
    }
}

pub fn smooth_confidence_weighted_observation(
    config: ConfidenceWeightedSmoothingConfig,
    previous: &StructuredObservation,
    current: &mut StructuredObservation,
) {
    if previous.points.len() != current.points.len() {
        return;
    }
    let confidence_weight = current.confidence.clamp(config.min_confidence_weight, 1.0);
    let alpha = config.alpha.clamp(0.0, 1.0) * confidence_weight;
    smooth_observation(alpha, previous, current);
}

impl ObservationSmoother {
    pub fn new(config: ObservationSmoothingConfig) -> Self {
        Self {
            config: normalized_observation_config(config),
            tracks: Default::default(),
            seen_ids: Default::default(),
        }
    }

    pub fn config(&self) -> ObservationSmoothingConfig {
        self.config
    }

    pub fn reset(&mut self) {
        self.tracks.clear();
        self.seen_ids.clear();
    }

    pub fn track(&self, id: u64) -> Option<&ObservationTrack> {
        self.tracks.get(&id)
    }

    pub fn apply(&mut self, observations: &mut [StructuredObservation]) {
        self.apply_at(observations, None);
    }

    pub fn apply_for_frame(
        &mut self,
        observations: &mut [StructuredObservation],
        frame_index: u64,
    ) {
        self.apply_at(observations, Some(frame_index));
    }

    fn apply_at(&mut self, observations: &mut [StructuredObservation], frame_index: Option<u64>) {
        self.seen_ids.clear();
        for observation in observations.iter_mut() {
            // A non-finite observation is passed through as it came, not
            // smoothed and not stored: it counts as a missed frame of its
            // track, so one bad value can never stick to the id.
            if !observation_is_finite(observation) {
                continue;
            }
            self.seen_ids.insert(observation.id);
            match self.tracks.get_mut(&observation.id) {
                Some(track) => {
                    if !should_reset_observation_track(self.config, &track.observation, observation)
                    {
                        smooth_observation(self.config.alpha, &track.observation, observation);
                    }
                    track.observation = observation.clone();
                    track.missing_frames = 0;
                    track.last_seen_frame = frame_index;
                }
                None => {
                    self.tracks.insert(
                        observation.id,
                        ObservationTrack {
                            observation: observation.clone(),
                            missing_frames: 0,
                            last_seen_frame: frame_index,
                        },
                    );
                }
            }
        }

        let seen_ids = &self.seen_ids;
        self.tracks.retain(|id, track| {
            if seen_ids.contains(id) {
                return true;
            }
            track.missing_frames = track.missing_frames.saturating_add(1);
            track.missing_frames <= self.config.max_missing_frames
        });
        observations.sort_by_key(|observation| observation.id);
    }
}

fn observation_is_finite(observation: &StructuredObservation) -> bool {
    observation.confidence.is_finite()
        && observation
            .points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite())
}

fn normalized_observation_config(config: ObservationSmoothingConfig) -> ObservationSmoothingConfig {
    ObservationSmoothingConfig {
        alpha: config.alpha.clamp(0.0, 1.0),
        max_missing_frames: config.max_missing_frames,
        reset_point_distance: config
            .reset_point_distance
            .map(|distance| distance.max(0.0)),
    }
}

fn should_reset_observation_track(
    config: ObservationSmoothingConfig,
    previous: &StructuredObservation,
    current: &StructuredObservation,
) -> bool {
    if previous.points.len() != current.points.len() {
        return true;
    }
    let Some(max_distance) = config.reset_point_distance else {
        return false;
    };
    let max_distance_sq = max_distance * max_distance;
    previous
        .points
        .iter()
        .zip(&current.points)
        .any(|(previous, current)| {
            let dx = current.x - previous.x;
            let dy = current.y - previous.y;
            dx.mul_add(dx, dy * dy) > max_distance_sq
        })
}

fn smooth_observation(
    alpha: f32,
    previous: &StructuredObservation,
    current: &mut StructuredObservation,
) {
    for (previous, current) in previous.points.iter().zip(&mut current.points) {
        current.x = smooth_f32(alpha, previous.x, current.x);
        current.y = smooth_f32(alpha, previous.y, current.y);
    }
    current.confidence = smooth_f32(alpha, previous.confidence, current.confidence);
}

fn smooth_f32(alpha: f32, previous: f32, current: f32) -> f32 {
    previous.mul_add(1.0 - alpha, current * alpha)
}
