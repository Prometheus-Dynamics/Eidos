use std::collections::HashMap;

use crate::{DetectionSmoother, DetectionTrack, SmoothingConfig};
use eidos_aruco::{ArucoDetection2d, ArucoDetections};

impl DetectionSmoother {
    pub fn new(config: SmoothingConfig) -> Self {
        Self {
            config: normalized_config(config),
            tracks: HashMap::new(),
            seen_ids: Default::default(),
        }
    }

    pub fn config(&self) -> SmoothingConfig {
        self.config
    }

    pub fn reset(&mut self) {
        self.tracks.clear();
        self.seen_ids.clear();
    }

    pub fn track(&self, id: u32) -> Option<&DetectionTrack> {
        self.tracks.get(&id)
    }

    pub fn apply(&mut self, detections: &mut ArucoDetections) {
        self.apply_at(detections, None);
    }

    pub fn apply_for_frame(&mut self, detections: &mut ArucoDetections, frame_index: u64) {
        self.apply_at(detections, Some(frame_index));
    }

    fn apply_at(&mut self, detections: &mut ArucoDetections, frame_index: Option<u64>) {
        self.seen_ids.clear();
        self.seen_ids.reserve(detections.items.len());
        for detection in &mut detections.items {
            self.seen_ids.insert(detection.id);
            match self.tracks.get_mut(&detection.id) {
                Some(track) => {
                    if !should_reset_track(self.config, &track.detection, detection) {
                        smooth_detection(self.config.alpha, &track.detection, detection);
                    }
                    track.detection = detection.clone();
                    track.missing_frames = 0;
                    track.last_seen_frame = frame_index;
                }
                None => {
                    self.tracks.insert(
                        detection.id,
                        DetectionTrack {
                            detection: detection.clone(),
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
        detections.items.sort_by_key(|detection| detection.id);
    }
}

fn normalized_config(config: SmoothingConfig) -> SmoothingConfig {
    SmoothingConfig {
        alpha: config.alpha.clamp(0.0, 1.0),
        max_missing_frames: config.max_missing_frames,
        reset_corner_distance: config.reset_corner_distance.map(|distance| distance.max(0)),
        max_smooth_hamming_distance: config.max_smooth_hamming_distance,
    }
}

fn should_reset_track(
    config: SmoothingConfig,
    previous: &ArucoDetection2d,
    current: &ArucoDetection2d,
) -> bool {
    if config
        .max_smooth_hamming_distance
        .is_some_and(|max| current.hamming_distance > max)
    {
        return true;
    }
    let Some(max_distance) = config.reset_corner_distance else {
        return false;
    };
    let max_distance_sq = (max_distance as i64).saturating_mul(max_distance as i64);
    previous
        .quad
        .corners
        .iter()
        .zip(current.quad.corners)
        .any(|(prev, curr)| {
            let dx = (prev.x as i64).saturating_sub(curr.x as i64);
            let dy = (prev.y as i64).saturating_sub(curr.y as i64);
            dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy)) > max_distance_sq
        })
}

fn smooth_detection(alpha: f32, previous: &ArucoDetection2d, current: &mut ArucoDetection2d) {
    for (prev, curr) in previous.quad.corners.iter().zip(&mut current.quad.corners) {
        curr.x = smooth_i32(alpha, prev.x, curr.x);
        curr.y = smooth_i32(alpha, prev.y, curr.y);
    }
}

fn smooth_i32(alpha: f32, previous: i32, current: i32) -> i32 {
    ((previous as f32 * (1.0 - alpha)) + (current as f32 * alpha)).round() as i32
}
