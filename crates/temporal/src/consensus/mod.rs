use std::collections::{HashMap, VecDeque};

use crate::{
    ConsensusConfig, ConsensusRejectReason, ConsensusRejectedObservation, ConsensusResult,
    ObservationConsensus, ObservationPoint, StructuredObservation,
};

impl ConsensusResult {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.accepted.clear();
        self.rejected.clear();
    }
}

impl Default for ConsensusResult {
    fn default() -> Self {
        Self {
            accepted: Vec::new(),
            rejected: Vec::new(),
        }
    }
}

impl ObservationConsensus {
    pub fn new(config: ConsensusConfig) -> Self {
        Self {
            config: normalized_consensus_config(config),
            frames: Default::default(),
            spare_frames: Vec::new(),
            grouped_indices: HashMap::new(),
        }
    }

    pub fn config(&self) -> ConsensusConfig {
        self.config
    }

    pub fn reset(&mut self) {
        while let Some(mut frame) = self.frames.pop_front() {
            frame.clear();
            self.spare_frames.push(frame);
        }
        self.grouped_indices.clear();
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn retained_frame_buffer_count(&self) -> usize {
        self.frames.len().saturating_add(self.spare_frames.len())
    }

    pub fn retained_observation_capacity(&self) -> usize {
        self.frames
            .iter()
            .chain(self.spare_frames.iter())
            .map(Vec::capacity)
            .sum()
    }

    pub fn update(&mut self, observations: &[StructuredObservation]) -> ConsensusResult {
        self.push_frame(observations);
        let mut result = ConsensusResult::default();
        self.evaluate_into_reusing_groups(&mut result);
        result
    }

    pub fn update_into(
        &mut self,
        observations: &[StructuredObservation],
        result: &mut ConsensusResult,
    ) {
        self.push_frame(observations);
        self.evaluate_into_reusing_groups(result);
    }

    fn push_frame(&mut self, observations: &[StructuredObservation]) {
        if self.frames.len() == self.config.window_frames {
            let mut frame = self
                .frames
                .pop_front()
                .expect("full consensus window should contain an oldest frame");
            frame.clear();
            self.spare_frames.push(frame);
        }
        let mut frame = self
            .spare_frames
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(observations.len()));
        frame.clear();
        frame.extend_from_slice(observations);
        self.frames.push_back(frame);
    }

    pub fn evaluate(&self) -> ConsensusResult {
        let mut result = ConsensusResult::default();
        self.evaluate_into(&mut result);
        result
    }

    pub fn evaluate_into(&self, result: &mut ConsensusResult) {
        let mut grouped: HashMap<u64, Vec<&StructuredObservation>> = HashMap::new();
        for frame in &self.frames {
            for observation in frame {
                grouped.entry(observation.id).or_default().push(observation);
            }
        }

        result.clear();
        result.accepted.reserve(grouped.len());
        result.rejected.reserve(grouped.len());
        for (id, observations) in grouped {
            match fuse_observations(self.config, id, &observations) {
                Ok(observation) => result.accepted.push(observation),
                Err(reason) => result.rejected.push(ConsensusRejectedObservation {
                    id,
                    votes: observations.len(),
                    reason,
                }),
            }
        }
        result.accepted.sort_by_key(|observation| observation.id);
        result.rejected.sort_by_key(|observation| observation.id);
    }

    fn evaluate_into_reusing_groups(&mut self, result: &mut ConsensusResult) {
        for observations in self.grouped_indices.values_mut() {
            observations.clear();
        }
        for (frame_index, frame) in self.frames.iter().enumerate() {
            for (observation_index, observation) in frame.iter().enumerate() {
                self.grouped_indices
                    .entry(observation.id)
                    .or_default()
                    .push((frame_index, observation_index));
            }
        }
        self.grouped_indices
            .retain(|_, observations| !observations.is_empty());

        result.clear();
        result.accepted.reserve(self.grouped_indices.len());
        result.rejected.reserve(self.grouped_indices.len());
        let mut observation_refs = Vec::new();
        for (&id, indices) in &self.grouped_indices {
            if indices.is_empty() {
                continue;
            }
            match fuse_indexed_observations(
                self.config,
                id,
                &self.frames,
                indices,
                &mut observation_refs,
            ) {
                Ok(observation) => result.accepted.push(observation),
                Err(reason) => result.rejected.push(ConsensusRejectedObservation {
                    id,
                    votes: indices.len(),
                    reason,
                }),
            }
        }
        result.accepted.sort_by_key(|observation| observation.id);
        result.rejected.sort_by_key(|observation| observation.id);
    }
}

fn fuse_indexed_observations<'a>(
    config: ConsensusConfig,
    id: u64,
    frames: &'a VecDeque<Vec<StructuredObservation>>,
    indices: &[(usize, usize)],
    observation_refs: &mut Vec<&'a StructuredObservation>,
) -> Result<StructuredObservation, ConsensusRejectReason> {
    if indices.len() < config.min_votes {
        return Err(ConsensusRejectReason::InsufficientVotes);
    }
    let first = indexed_observation(frames, indices[0]);
    let point_count = first.points.len();
    if indices
        .iter()
        .any(|&index| indexed_observation(frames, index).points.len() != point_count)
    {
        return Err(ConsensusRejectReason::MismatchedPointCount);
    }
    if config.outlier_distance.is_none() && config.trim_fraction == 0.0 {
        return Ok(mean_indexed_observation(id, frames, indices, point_count));
    }

    observation_refs.clear();
    observation_refs.reserve(indices.len());
    for &index in indices {
        observation_refs.push(indexed_observation(frames, index));
    }
    fuse_observations(config, id, observation_refs)
}

fn indexed_observation(
    frames: &VecDeque<Vec<StructuredObservation>>,
    index: (usize, usize),
) -> &StructuredObservation {
    &frames[index.0][index.1]
}

fn normalized_consensus_config(config: ConsensusConfig) -> ConsensusConfig {
    let window_frames = config.window_frames.max(1);
    ConsensusConfig {
        window_frames,
        min_votes: config.min_votes.max(1).min(window_frames),
        trim_fraction: config.trim_fraction.clamp(0.0, 0.49),
        outlier_distance: config.outlier_distance.map(|distance| distance.max(0.0)),
    }
}

fn fuse_observations(
    config: ConsensusConfig,
    id: u64,
    observations: &[&StructuredObservation],
) -> Result<StructuredObservation, ConsensusRejectReason> {
    if observations.len() < config.min_votes {
        return Err(ConsensusRejectReason::InsufficientVotes);
    }
    let point_count = observations[0].points.len();
    if observations
        .iter()
        .any(|observation| observation.points.len() != point_count)
    {
        return Err(ConsensusRejectReason::MismatchedPointCount);
    }
    if config.outlier_distance.is_none() && config.trim_fraction == 0.0 {
        return Ok(mean_observation(id, observations, point_count));
    }
    let inliers = inlier_observations(config, observations, point_count);
    if inliers.len() < config.min_votes {
        return Err(ConsensusRejectReason::OutlierRejected);
    }
    if config.trim_fraction == 0.0 {
        return Ok(mean_observation(id, &inliers, point_count));
    }

    let mut points = Vec::with_capacity(point_count);
    for point_index in 0..point_count {
        let xs: Vec<_> = inliers
            .iter()
            .map(|observation| observation.points[point_index].x)
            .collect();
        let ys: Vec<_> = inliers
            .iter()
            .map(|observation| observation.points[point_index].y)
            .collect();
        points.push(ObservationPoint {
            x: trimmed_mean(xs, config.trim_fraction),
            y: trimmed_mean(ys, config.trim_fraction),
        });
    }
    let confidence = trimmed_mean(
        inliers
            .iter()
            .map(|observation| observation.confidence)
            .collect(),
        config.trim_fraction,
    );
    Ok(StructuredObservation {
        id,
        points,
        confidence,
    })
}

fn mean_observation(
    id: u64,
    observations: &[&StructuredObservation],
    point_count: usize,
) -> StructuredObservation {
    let observation_count = observations.len() as f32;
    let mut points = Vec::with_capacity(point_count);
    for point_index in 0..point_count {
        let mut x_sum = 0.0;
        let mut y_sum = 0.0;
        for observation in observations {
            x_sum += observation.points[point_index].x;
            y_sum += observation.points[point_index].y;
        }
        points.push(ObservationPoint {
            x: x_sum / observation_count,
            y: y_sum / observation_count,
        });
    }
    let confidence = observations
        .iter()
        .map(|observation| observation.confidence)
        .sum::<f32>()
        / observation_count;
    StructuredObservation {
        id,
        points,
        confidence,
    }
}

fn mean_indexed_observation(
    id: u64,
    frames: &VecDeque<Vec<StructuredObservation>>,
    indices: &[(usize, usize)],
    point_count: usize,
) -> StructuredObservation {
    let observation_count = indices.len() as f32;
    let mut points = Vec::with_capacity(point_count);
    for point_index in 0..point_count {
        let mut x_sum = 0.0;
        let mut y_sum = 0.0;
        for &index in indices {
            let observation = indexed_observation(frames, index);
            x_sum += observation.points[point_index].x;
            y_sum += observation.points[point_index].y;
        }
        points.push(ObservationPoint {
            x: x_sum / observation_count,
            y: y_sum / observation_count,
        });
    }
    let confidence = indices
        .iter()
        .map(|&index| indexed_observation(frames, index).confidence)
        .sum::<f32>()
        / observation_count;
    StructuredObservation {
        id,
        points,
        confidence,
    }
}

fn inlier_observations<'a>(
    config: ConsensusConfig,
    observations: &[&'a StructuredObservation],
    point_count: usize,
) -> Vec<&'a StructuredObservation> {
    let Some(max_distance) = config.outlier_distance else {
        return observations.to_vec();
    };
    let median_points = median_points(observations, point_count);
    observations
        .iter()
        .copied()
        .filter(|observation| {
            observation
                .points
                .iter()
                .zip(&median_points)
                .all(|(point, median)| point_distance(*point, *median) <= max_distance)
        })
        .collect()
}

fn median_points(
    observations: &[&StructuredObservation],
    point_count: usize,
) -> Vec<ObservationPoint> {
    let mut points = Vec::with_capacity(point_count);
    for point_index in 0..point_count {
        let xs: Vec<_> = observations
            .iter()
            .map(|observation| observation.points[point_index].x)
            .collect();
        let ys: Vec<_> = observations
            .iter()
            .map(|observation| observation.points[point_index].y)
            .collect();
        points.push(ObservationPoint {
            x: median(xs),
            y: median(ys),
        });
    }
    points
}

fn trimmed_mean(mut values: Vec<f32>, trim_fraction: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f32::total_cmp);
    let trim = ((values.len() as f32) * trim_fraction).floor() as usize;
    let start = trim.min(values.len().saturating_sub(1));
    let end = values.len().saturating_sub(trim).max(start + 1);
    let kept = &values[start..end];
    kept.iter().sum::<f32>() / kept.len() as f32
}

fn median(values: Vec<f32>) -> f32 {
    trimmed_mean(values, 0.5)
}

fn point_distance(lhs: ObservationPoint, rhs: ObservationPoint) -> f32 {
    let dx = lhs.x - rhs.x;
    let dy = lhs.y - rhs.y;
    dx.mul_add(dx, dy * dy).sqrt()
}
