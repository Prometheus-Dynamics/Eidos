mod consensus;
mod detection;
mod observation;
mod pose;
mod prediction;
mod stabilization;
pub mod tag_tracking;
mod types;

pub use observation::{observation_from, smooth_confidence_weighted_observation};
pub use pose::*;
pub use prediction::{kalman_filter_decision, predict_observation, predict_observation_into};
pub use tag_tracking::{
    FrameChangeCue, FramePlan, FullSearchReason, LossSearch, TagTrack, TagTracker,
    TagTrackerConfig, TrackRoi, TrackUpdate,
};
pub use types::*;

#[cfg(test)]
mod tests;
