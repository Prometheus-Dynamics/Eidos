use alloc::collections::{BTreeMap, VecDeque};

use crate::id_table::{IdMap, IdSet};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_aruco::ArucoDetection2d;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SmoothingConfig {
    pub alpha: f32,
    pub max_missing_frames: u32,
    pub reset_corner_distance: Option<i32>,
    pub max_smooth_hamming_distance: Option<u8>,
}

impl Default for SmoothingConfig {
    fn default() -> Self {
        Self {
            alpha: 0.5,
            max_missing_frames: 5,
            reset_corner_distance: None,
            max_smooth_hamming_distance: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PoseSmoothingConfig {
    pub alpha: f32,
    pub normalize_rotation: bool,
}

impl Default for PoseSmoothingConfig {
    fn default() -> Self {
        Self {
            alpha: 0.5,
            normalize_rotation: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DetectionTrack {
    pub detection: ArucoDetection2d,
    pub missing_frames: u32,
    pub last_seen_frame: Option<u64>,
}

pub struct DetectionSmoother {
    pub(crate) config: SmoothingConfig,
    pub(crate) tracks: IdMap<u32, DetectionTrack>,
    pub(crate) seen_ids: IdSet<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ObservationSmoothingConfig {
    pub alpha: f32,
    pub max_missing_frames: u32,
    pub reset_point_distance: Option<f32>,
}

impl Default for ObservationSmoothingConfig {
    fn default() -> Self {
        Self {
            alpha: 0.5,
            max_missing_frames: 5,
            reset_point_distance: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ObservationPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StructuredObservation {
    pub id: u64,
    pub points: Vec<ObservationPoint>,
    pub confidence: f32,
}

impl Clone for StructuredObservation {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            points: self.points.clone(),
            confidence: self.confidence,
        }
    }

    /// Reuses `self.points`' buffer; the derived form would allocate a new
    /// one each time a track takes a new observation.
    fn clone_from(&mut self, source: &Self) {
        self.id = source.id;
        self.points.clone_from(&source.points);
        self.confidence = source.confidence;
    }
}

pub trait TemporalObservation {
    fn observation_id(&self) -> u64;
    fn observation_points(&self) -> &[ObservationPoint];
    fn observation_confidence(&self) -> f32;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ObservationTrack {
    pub observation: StructuredObservation,
    pub missing_frames: u32,
    pub last_seen_frame: Option<u64>,
}

pub struct ObservationSmoother {
    pub(crate) config: ObservationSmoothingConfig,
    pub(crate) tracks: IdMap<u64, ObservationTrack>,
    pub(crate) seen_ids: IdSet<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RotationSmoothingConfig {
    pub alpha: f32,
    pub wrap_radians: bool,
}

impl Default for RotationSmoothingConfig {
    fn default() -> Self {
        Self {
            alpha: 0.5,
            wrap_radians: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ConfidenceWeightedSmoothingConfig {
    pub alpha: f32,
    pub min_confidence_weight: f32,
}

impl Default for ConfidenceWeightedSmoothingConfig {
    fn default() -> Self {
        Self {
            alpha: 0.5,
            min_confidence_weight: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PoseObservation {
    pub id: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub confidence: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseObservationTrack {
    pub observation: PoseObservation,
    pub missing_frames: u32,
    pub last_seen_frame: Option<u64>,
}

pub struct PoseObservationSmoother {
    pub(crate) config: PoseSmoothingConfig,
    pub(crate) max_missing_frames: u32,
    pub(crate) tracks: IdMap<u64, PoseObservationTrack>,
    pub(crate) seen_ids: IdSet<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TrackLifecycle {
    Tentative,
    Confirmed,
    Lost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrackAssociationGate {
    pub max_point_distance: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrackStabilizationConfig {
    pub min_confirmed_observations: u32,
    pub max_missing_frames: u32,
    pub quality_decay: f32,
    pub association_gate: TrackAssociationGate,
}

impl Default for TrackStabilizationConfig {
    fn default() -> Self {
        Self {
            min_confirmed_observations: 2,
            max_missing_frames: 5,
            quality_decay: 0.8,
            association_gate: TrackAssociationGate::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StabilizedTrack {
    pub id: u64,
    pub observation: StructuredObservation,
    pub lifecycle: TrackLifecycle,
    pub age_frames: u32,
    pub hit_frames: u32,
    pub missing_frames: u32,
    pub quality: f32,
    pub first_seen_frame: Option<u64>,
    pub last_seen_frame: Option<u64>,
}

pub struct TrackStabilizer {
    pub(crate) config: TrackStabilizationConfig,
    pub(crate) tracks: IdMap<u64, StabilizedTrack>,
    pub(crate) seen_ids: IdSet<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ConsensusConfig {
    pub window_frames: usize,
    pub min_votes: usize,
    pub trim_fraction: f32,
    pub outlier_distance: Option<f32>,
}

impl Default for ConsensusConfig {
    fn default() -> Self {
        Self {
            window_frames: 5,
            min_votes: 3,
            trim_fraction: 0.0,
            outlier_distance: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ConsensusRejectReason {
    InsufficientVotes,
    MismatchedPointCount,
    OutlierRejected,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConsensusRejectedObservation {
    pub id: u64,
    pub votes: usize,
    pub reason: ConsensusRejectReason,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsensusResult {
    pub accepted: Vec<StructuredObservation>,
    pub rejected: Vec<ConsensusRejectedObservation>,
}

pub struct ObservationConsensus {
    pub(crate) config: ConsensusConfig,
    pub(crate) frames: VecDeque<Vec<StructuredObservation>>,
    pub(crate) spare_frames: Vec<Vec<StructuredObservation>>,
    pub(crate) grouped_indices: BTreeMap<u64, Vec<(usize, usize)>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PredictionMode {
    ConstantPosition,
    ConstantVelocity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PredictionConfig {
    pub mode: PredictionMode,
    pub horizon_frames: f32,
    pub velocity_damping: f32,
}

impl Default for PredictionConfig {
    fn default() -> Self {
        Self {
            mode: PredictionMode::ConstantPosition,
            horizon_frames: 1.0,
            velocity_damping: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ObservationVelocity {
    pub dx: f32,
    pub dy: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PredictedObservation {
    pub observation: StructuredObservation,
    pub velocities: Vec<ObservationVelocity>,
}

impl Default for PredictedObservation {
    fn default() -> Self {
        Self {
            observation: StructuredObservation {
                id: 0,
                points: Vec::new(),
                confidence: 0.0,
            },
            velocities: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PredictionError {
    EmptyHistory,
    MismatchedObservationIds,
    MismatchedPointCount,
}
