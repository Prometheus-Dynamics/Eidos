use crate::{
    PoseObservation, PoseObservationSmoother, PoseObservationTrack, PoseSmoothingConfig,
    RotationSmoothingConfig,
};
use eidos_aruco::TagPose;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub fn smooth_tag_pose(config: PoseSmoothingConfig, previous: &TagPose, current: &mut TagPose) {
    let alpha = config.alpha.clamp(0.0, 1.0);
    for (prev, curr) in previous.translation.iter().zip(&mut current.translation) {
        *curr = smooth_f32(alpha, *prev, *curr);
    }
    align_quaternion_hemisphere(&previous.rotation, &mut current.rotation);
    for (prev, curr) in previous.rotation.iter().zip(&mut current.rotation) {
        *curr = smooth_f32(alpha, *prev, *curr);
    }
    if config.normalize_rotation {
        normalize_quaternion(&mut current.rotation);
    }
}

pub fn smooth_rotation_radians(
    config: RotationSmoothingConfig,
    previous: f32,
    current: f32,
) -> f32 {
    let alpha = config.alpha.clamp(0.0, 1.0);
    if !config.wrap_radians {
        return smooth_f32(alpha, previous, current);
    }
    let delta = wrap_angle_radians(current - previous);
    previous + delta * alpha
}

impl PoseObservationSmoother {
    pub fn new(config: PoseSmoothingConfig, max_missing_frames: u32) -> Self {
        Self {
            config,
            max_missing_frames,
            tracks: Default::default(),
            seen_ids: Default::default(),
        }
    }

    pub fn reset(&mut self) {
        self.tracks.clear();
        self.seen_ids.clear();
    }

    pub fn track(&self, id: u64) -> Option<&PoseObservationTrack> {
        self.tracks.get(&id)
    }

    pub fn apply(&mut self, observations: &mut [PoseObservation]) {
        self.apply_at(observations, None);
    }

    pub fn apply_for_frame(&mut self, observations: &mut [PoseObservation], frame_index: u64) {
        self.apply_at(observations, Some(frame_index));
    }

    fn apply_at(&mut self, observations: &mut [PoseObservation], frame_index: Option<u64>) {
        self.seen_ids.clear();
        for observation in observations.iter_mut() {
            // A non-finite observation is passed through as it came, not
            // smoothed and not stored: it counts as a missed frame of its
            // track, so one bad value can never stick to the id.
            if !pose_is_finite(observation) {
                continue;
            }
            self.seen_ids.insert(observation.id);
            match self.tracks.get_mut(&observation.id) {
                Some(track) => {
                    smooth_pose_observation(self.config, &track.observation, observation);
                    track.observation = *observation;
                    track.missing_frames = 0;
                    track.last_seen_frame = frame_index;
                }
                None => {
                    self.tracks.insert(
                        observation.id,
                        PoseObservationTrack {
                            observation: *observation,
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
            track.missing_frames <= self.max_missing_frames
        });
        observations.sort_by_key(|observation| observation.id);
    }
}

fn pose_is_finite(observation: &PoseObservation) -> bool {
    observation.position.iter().all(|v| v.is_finite())
        && observation.rotation.iter().all(|v| v.is_finite())
        && observation.confidence.is_finite()
}

fn smooth_pose_observation(
    config: PoseSmoothingConfig,
    previous: &PoseObservation,
    current: &mut PoseObservation,
) {
    let alpha = config.alpha.clamp(0.0, 1.0);
    for (prev, curr) in previous.position.iter().zip(&mut current.position) {
        *curr = smooth_f32(alpha, *prev, *curr);
    }
    align_quaternion_hemisphere(&previous.rotation, &mut current.rotation);
    for (prev, curr) in previous.rotation.iter().zip(&mut current.rotation) {
        *curr = smooth_f32(alpha, *prev, *curr);
    }
    if config.normalize_rotation {
        normalize_quaternion(&mut current.rotation);
    }
    current.confidence = smooth_f32(alpha, previous.confidence, current.confidence);
}

fn smooth_f32(alpha: f32, previous: f32, current: f32) -> f32 {
    previous.mul_add(1.0 - alpha, current * alpha)
}

fn normalize_quaternion(rotation: &mut [f32; 4]) {
    let len_sq = rotation.iter().map(|v| v * v).sum::<f32>();
    if len_sq <= f32::EPSILON {
        return;
    }
    let inv_len = 1.0 / len_sq.sqrt();
    for value in rotation {
        *value *= inv_len;
    }
}

fn align_quaternion_hemisphere(previous: &[f32; 4], current: &mut [f32; 4]) {
    let dot = previous
        .iter()
        .zip(current.iter())
        .map(|(previous, current)| previous * current)
        .sum::<f32>();
    if dot < 0.0 {
        for value in current {
            *value = -*value;
        }
    }
}

fn wrap_angle_radians(angle: f32) -> f32 {
    let tau = core::f32::consts::TAU;
    (angle + core::f32::consts::PI).rem_euclid(tau) - core::f32::consts::PI
}
