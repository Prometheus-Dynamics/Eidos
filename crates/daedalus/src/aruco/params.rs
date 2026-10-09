//! Config enums of the ArUco nodes.
//!
//! Each is a Daedalus enum type (`DaedalusTypeExpr`) whose variants carry a
//! stable snake-case name (the `serde` rename, which Daedalus reads for the
//! enum's schema and for constants). Graph constants may give a variant by
//! name (`"aruco_4x4_50"`, case-insensitive), as a `Value::Enum`, or by
//! index.

use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::{DaedalusToValue, DaedalusTypeExpr};
use eidos_aruco::{ArucoDictionaryKind, BitGridSampleMode};
use serde::{Deserialize, Serialize};

/// Marker dictionary: the ArUco families and the AprilTag families,
/// which the same stages decode (AprilTag markers are dictionaries of
/// the same square-marker pipeline).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:aruco_dictionary")]
pub enum Dictionary {
    #[serde(rename = "aruco_4x4_50")]
    Aruco4x4_50,
    #[serde(rename = "aruco_4x4_100")]
    Aruco4x4_100,
    #[serde(rename = "aruco_4x4_250")]
    Aruco4x4_250,
    #[serde(rename = "aruco_4x4_1000")]
    Aruco4x4_1000,
    #[serde(rename = "aruco_5x5_50")]
    Aruco5x5_50,
    #[serde(rename = "aruco_5x5_100")]
    Aruco5x5_100,
    #[serde(rename = "aruco_5x5_250")]
    Aruco5x5_250,
    #[serde(rename = "aruco_5x5_1000")]
    Aruco5x5_1000,
    #[serde(rename = "aruco_6x6_50")]
    Aruco6x6_50,
    #[serde(rename = "aruco_6x6_100")]
    Aruco6x6_100,
    #[serde(rename = "aruco_6x6_250")]
    Aruco6x6_250,
    #[serde(rename = "aruco_6x6_1000")]
    Aruco6x6_1000,
    #[serde(rename = "aruco_7x7_50")]
    Aruco7x7_50,
    #[serde(rename = "aruco_7x7_100")]
    Aruco7x7_100,
    #[serde(rename = "aruco_7x7_250")]
    Aruco7x7_250,
    #[serde(rename = "aruco_7x7_1000")]
    Aruco7x7_1000,
    #[serde(rename = "aruco_original")]
    ArucoOriginal,
    #[serde(rename = "aruco_mip_36h12")]
    ArucoMip36h12,
    #[serde(rename = "apriltag_16h5")]
    AprilTag16h5,
    #[serde(rename = "apriltag_25h9")]
    AprilTag25h9,
    #[serde(rename = "apriltag_36h10")]
    AprilTag36h10,
    #[serde(rename = "apriltag_36h11")]
    AprilTag36h11,
}

impl Dictionary {
    /// The Eidos dictionary.
    pub fn kind(self) -> ArucoDictionaryKind {
        match self {
            Self::Aruco4x4_50 => ArucoDictionaryKind::Aruco4x4_50,
            Self::Aruco4x4_100 => ArucoDictionaryKind::Aruco4x4_100,
            Self::Aruco4x4_250 => ArucoDictionaryKind::Aruco4x4_250,
            Self::Aruco4x4_1000 => ArucoDictionaryKind::Aruco4x4_1000,
            Self::Aruco5x5_50 => ArucoDictionaryKind::Aruco5x5_50,
            Self::Aruco5x5_100 => ArucoDictionaryKind::Aruco5x5_100,
            Self::Aruco5x5_250 => ArucoDictionaryKind::Aruco5x5_250,
            Self::Aruco5x5_1000 => ArucoDictionaryKind::Aruco5x5_1000,
            Self::Aruco6x6_50 => ArucoDictionaryKind::Aruco6x6_50,
            Self::Aruco6x6_100 => ArucoDictionaryKind::Aruco6x6_100,
            Self::Aruco6x6_250 => ArucoDictionaryKind::Aruco6x6_250,
            Self::Aruco6x6_1000 => ArucoDictionaryKind::Aruco6x6_1000,
            Self::Aruco7x7_50 => ArucoDictionaryKind::Aruco7x7_50,
            Self::Aruco7x7_100 => ArucoDictionaryKind::Aruco7x7_100,
            Self::Aruco7x7_250 => ArucoDictionaryKind::Aruco7x7_250,
            Self::Aruco7x7_1000 => ArucoDictionaryKind::Aruco7x7_1000,
            Self::ArucoOriginal => ArucoDictionaryKind::ArucoOriginal,
            Self::ArucoMip36h12 => ArucoDictionaryKind::ArucoMip36h12,
            Self::AprilTag16h5 => ArucoDictionaryKind::AprilTag16h5,
            Self::AprilTag25h9 => ArucoDictionaryKind::AprilTag25h9,
            Self::AprilTag36h10 => ArucoDictionaryKind::AprilTag36h10,
            Self::AprilTag36h11 => ArucoDictionaryKind::AprilTag36h11,
        }
    }

    /// The variant's stable name (`aruco_4x4_50`).
    pub fn name(self) -> String {
        match self.to_value() {
            Value::Enum(variant) => variant.name,
            _ => String::new(),
        }
    }

    /// Whether this is one of the AprilTag families.
    pub fn is_apriltag(self) -> bool {
        matches!(
            self,
            Self::AprilTag16h5 | Self::AprilTag25h9 | Self::AprilTag36h10 | Self::AprilTag36h11
        )
    }
}

/// How the decoder reads each bit cell and picks its threshold
/// (`BitGridSampleMode`).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:aruco_sampler")]
pub enum Sampler {
    /// One pixel per cell against `threshold`.
    #[serde(rename = "point")]
    Point,
    /// Mean of a five-pixel cross per cell against `threshold`.
    #[serde(rename = "cross5_mean")]
    Cross5Mean,
    /// 3x3 mean per cell against `threshold`.
    #[serde(rename = "mean3x3")]
    Mean3x3,
    /// 3x3 mean per cell, thresholded per quad with Otsu over the whole
    /// grid. The default.
    #[serde(rename = "mean3x3_otsu")]
    Mean3x3Otsu,
    #[serde(rename = "mean3x3_border_adaptive")]
    Mean3x3BorderAdaptive,
    #[serde(rename = "mean3x3_border_sweep3")]
    Mean3x3BorderSweep3,
    #[serde(rename = "mean3x3_minmax")]
    Mean3x3MinMax,
    #[serde(rename = "mean3x3_threshold_sweep5")]
    Mean3x3ThresholdSweep5,
    #[serde(rename = "mean3x3_threshold_sweep7")]
    Mean3x3ThresholdSweep7,
    /// Best-Hamming threshold sweep; keep validation on with small
    /// dictionaries.
    #[serde(rename = "mean3x3_best_hamming")]
    Mean3x3BestHamming,
    #[serde(rename = "mean3x3_best_hamming_perspective")]
    Mean3x3BestHammingPerspective,
}

impl Sampler {
    /// The Eidos sample mode.
    pub fn mode(self) -> BitGridSampleMode {
        match self {
            Self::Point => BitGridSampleMode::Point,
            Self::Cross5Mean => BitGridSampleMode::Cross5Mean,
            Self::Mean3x3 => BitGridSampleMode::Mean3x3,
            Self::Mean3x3Otsu => BitGridSampleMode::Mean3x3Otsu,
            Self::Mean3x3BorderAdaptive => BitGridSampleMode::Mean3x3BorderAdaptive,
            Self::Mean3x3BorderSweep3 => BitGridSampleMode::Mean3x3BorderSweep3,
            Self::Mean3x3MinMax => BitGridSampleMode::Mean3x3MinMax,
            Self::Mean3x3ThresholdSweep5 => BitGridSampleMode::Mean3x3ThresholdSweep5,
            Self::Mean3x3ThresholdSweep7 => BitGridSampleMode::Mean3x3ThresholdSweep7,
            Self::Mean3x3BestHamming => BitGridSampleMode::Mean3x3BestHamming,
            Self::Mean3x3BestHammingPerspective => BitGridSampleMode::Mean3x3BestHammingPerspective,
        }
    }
}

/// When a missed track brings on a full search (`eidos_temporal::LossSearch`).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:loss_search")]
pub enum LossSearch {
    /// A missed track does not change the schedule.
    #[serde(rename = "off")]
    Off,
    /// The frame after a missed track is a full search.
    #[serde(rename = "next_frame")]
    NextFrame,
    /// A frame whose tracked pass missed a track is searched again in full.
    #[serde(rename = "same_frame")]
    SameFrame,
    /// Staged recovery, the default: a widened window around the missed
    /// track on the same frame, a full search only after
    /// `loss_full_search_after` misses; tracks leaving the frame end.
    #[serde(rename = "recover")]
    Recover,
}

impl LossSearch {
    /// The tracker's loss policy.
    pub fn policy(self) -> eidos_temporal::LossSearch {
        match self {
            Self::Off => eidos_temporal::LossSearch::Off,
            Self::NextFrame => eidos_temporal::LossSearch::NextFrame,
            Self::SameFrame => eidos_temporal::LossSearch::SameFrame,
            Self::Recover => eidos_temporal::LossSearch::Recover,
        }
    }
}
