use crate::{
    StabilizedTrack, StructuredObservation, TrackLifecycle, TrackStabilizationConfig,
    TrackStabilizer,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl TrackStabilizer {
    pub fn new(config: TrackStabilizationConfig) -> Self {
        Self {
            config: normalized_track_config(config),
            tracks: Default::default(),
            seen_ids: Default::default(),
        }
    }

    pub fn config(&self) -> TrackStabilizationConfig {
        self.config
    }

    pub fn reset(&mut self) {
        self.tracks.clear();
        self.seen_ids.clear();
    }

    pub fn track(&self, id: u64) -> Option<&StabilizedTrack> {
        self.tracks.get(&id)
    }

    pub fn update(&mut self, observations: &[StructuredObservation]) -> Vec<StabilizedTrack> {
        let mut tracks = Vec::with_capacity(self.tracks.len().max(observations.len()));
        self.update_at_into(observations, None, &mut tracks);
        tracks
    }

    pub fn update_into(
        &mut self,
        observations: &[StructuredObservation],
        tracks: &mut Vec<StabilizedTrack>,
    ) {
        self.update_at_into(observations, None, tracks);
    }

    pub fn update_for_frame(
        &mut self,
        observations: &[StructuredObservation],
        frame_index: u64,
    ) -> Vec<StabilizedTrack> {
        let mut tracks = Vec::with_capacity(self.tracks.len().max(observations.len()));
        self.update_at_into(observations, Some(frame_index), &mut tracks);
        tracks
    }

    pub fn update_for_frame_into(
        &mut self,
        observations: &[StructuredObservation],
        frame_index: u64,
        tracks: &mut Vec<StabilizedTrack>,
    ) {
        self.update_at_into(observations, Some(frame_index), tracks);
    }

    fn update_at_into(
        &mut self,
        observations: &[StructuredObservation],
        frame_index: Option<u64>,
        output: &mut Vec<StabilizedTrack>,
    ) {
        self.seen_ids.clear();
        for observation in observations.iter().rev() {
            if !self.seen_ids.insert(observation.id) {
                continue;
            }
            match self.tracks.get_mut(&observation.id) {
                Some(track) => update_seen_track(self.config, track, observation, frame_index),
                None => {
                    self.tracks.insert(
                        observation.id,
                        new_track(self.config, observation.clone(), frame_index),
                    );
                }
            }
        }

        let seen_ids = &self.seen_ids;
        for (id, track) in self.tracks.iter_mut() {
            if seen_ids.contains(id) {
                continue;
            }
            track.age_frames = track.age_frames.saturating_add(1);
            track.missing_frames = track.missing_frames.saturating_add(1);
            track.lifecycle = TrackLifecycle::Lost;
            track.quality *= self.config.quality_decay;
        }

        self.tracks.retain(|_, track| {
            track.missing_frames <= self.config.max_missing_frames && track.quality > 0.0
        });
        output.clear();
        output.reserve(self.tracks.len());
        output.extend(self.tracks.values().cloned());
        output.sort_by_key(|track| track.id);
    }
}

fn normalized_track_config(config: TrackStabilizationConfig) -> TrackStabilizationConfig {
    TrackStabilizationConfig {
        min_confirmed_observations: config.min_confirmed_observations.max(1),
        max_missing_frames: config.max_missing_frames,
        quality_decay: config.quality_decay.clamp(0.0, 1.0),
        association_gate: crate::TrackAssociationGate {
            max_point_distance: config
                .association_gate
                .max_point_distance
                .map(|distance| distance.max(0.0)),
        },
    }
}

fn new_track(
    config: TrackStabilizationConfig,
    observation: StructuredObservation,
    frame_index: Option<u64>,
) -> StabilizedTrack {
    let mut track = StabilizedTrack {
        id: observation.id,
        quality: observation.confidence.clamp(0.0, 1.0),
        observation,
        lifecycle: TrackLifecycle::Tentative,
        age_frames: 1,
        hit_frames: 1,
        missing_frames: 0,
        first_seen_frame: frame_index,
        last_seen_frame: frame_index,
    };
    refresh_lifecycle(config, &mut track);
    track
}

fn update_seen_track(
    config: TrackStabilizationConfig,
    track: &mut StabilizedTrack,
    observation: &StructuredObservation,
    frame_index: Option<u64>,
) {
    if !passes_association_gate(config, &track.observation, observation) {
        track.observation.clone_from(observation);
        track.age_frames = 1;
        track.hit_frames = 1;
        track.missing_frames = 0;
        track.quality = observation.confidence.clamp(0.0, 1.0);
        track.first_seen_frame = frame_index;
        track.last_seen_frame = frame_index;
        track.lifecycle = TrackLifecycle::Tentative;
        refresh_lifecycle(config, track);
        return;
    }

    track.observation.clone_from(observation);
    track.age_frames = track.age_frames.saturating_add(1);
    track.hit_frames = track.hit_frames.saturating_add(1);
    track.missing_frames = 0;
    track.quality = observation.confidence.clamp(0.0, 1.0);
    track.last_seen_frame = frame_index;
    refresh_lifecycle(config, track);
}

fn refresh_lifecycle(config: TrackStabilizationConfig, track: &mut StabilizedTrack) {
    track.lifecycle = if track.hit_frames >= config.min_confirmed_observations {
        TrackLifecycle::Confirmed
    } else {
        TrackLifecycle::Tentative
    };
}

fn passes_association_gate(
    config: TrackStabilizationConfig,
    previous: &StructuredObservation,
    current: &StructuredObservation,
) -> bool {
    if previous.points.len() != current.points.len() {
        return false;
    }
    let Some(max_distance) = config.association_gate.max_point_distance else {
        return true;
    };
    let max_distance_sq = max_distance * max_distance;
    previous
        .points
        .iter()
        .zip(&current.points)
        .all(|(prev, curr)| {
            let dx = curr.x - prev.x;
            let dy = curr.y - prev.y;
            dx.mul_add(dx, dy * dy) <= max_distance_sq
        })
}
