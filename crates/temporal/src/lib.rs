//! Temporal state for Eidos detections: smoothing, prediction, track
//! lifecycles, consensus, and tag tracking for tracked detection.
//!
//! - [`DetectionSmoother`], [`ObservationSmoother`], [`TrackStabilizer`],
//!   [`ObservationConsensus`] and the pose smoothers filter detections and
//!   observations across frames;
//! - [`predict_observation`] predicts an observation with constant position
//!   or constant velocity ([`PredictionMode`]);
//! - [`KalmanFilter`] is a linear Kalman filter, with the constant-velocity
//!   models [`ConstantVelocityPoint`] and [`ConstantVelocityBox`];
//!   [`KalmanTracker`] tracks any detector's points or boxes with them,
//!   associating detections to tracks by gated Hungarian assignment
//!   ([`associate`], [`HungarianSolver`]) on distance or IoU;
//! - [`tag_tracking`]: [`TagTracker`], the capacity-bounded track table and
//!   per-frame search plan of tracked tag detection (full search on a
//!   schedule, on a lost track, on a frame change or on request; windows
//!   around predicted tags in between), and [`FrameChangeCue`], the cheap
//!   global change measure. The detector that runs the ArUco/AprilTag stages
//!   on that plan is `eidos_detectors::aruco::TrackedTagDetector`; the
//!   [`tag_tracking`] module docs state what a tracked frame guarantees
//!   against full search.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

mod association;
mod consensus;
mod detection;
mod id_table;
mod kalman;
mod observation;
mod pose;
mod prediction;
mod stabilization;
pub mod tag_tracking;
mod types;

pub use association::{
    Association, HungarianSolver, KalmanTrack, KalmanTracker, KalmanTrackerConfig, TrackBox,
    TrackPoint, TrackedMeasurement, associate,
};
pub use kalman::{
    ConstantVelocityBox, ConstantVelocityConfig, ConstantVelocityPoint, KalmanError, KalmanFilter,
};
pub use observation::{observation_from, smooth_confidence_weighted_observation};
pub use pose::*;
pub use prediction::{predict_observation, predict_observation_into};
pub use tag_tracking::{
    ChangeCueSlices, FrameChangeCue, FramePlan, FullSearchReason, LossSearch, TagTrack, TagTracker,
    TagTrackerConfig, TrackRoi, TrackUpdate,
};
pub use types::*;

#[cfg(test)]
mod tests;
