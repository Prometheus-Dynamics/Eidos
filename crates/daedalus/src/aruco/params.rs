//! Config enums of the ArUco nodes.
//!
//! Each is a Daedalus enum type (`DaedalusTypeExpr`) whose variants carry a
//! stable snake-case name (the `serde` rename, which Daedalus reads for the
//! enum's schema and for constants). Graph constants may give a variant by
//! name (`"aruco_4x4_50"`, case-insensitive), as a `Value::Enum`, or by
//! index.

use daedalus::prelude::Type;
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_aruco::{ArucoDictionaryKind, BitGridSampleMode};
use serde::{Deserialize, Serialize};

/// Marker dictionary: the ArUco families and the AprilTag families,
/// which the same stages decode (AprilTag markers are dictionaries of
/// the same square-marker pipeline).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

impl Typed for Dictionary {
    const KEY: TypeKey = TypeKey::new("eidos:aruco_dictionary");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "aruco_4x4_50",
            payload: None,
        },
        Variant {
            name: "aruco_4x4_100",
            payload: None,
        },
        Variant {
            name: "aruco_4x4_250",
            payload: None,
        },
        Variant {
            name: "aruco_4x4_1000",
            payload: None,
        },
        Variant {
            name: "aruco_5x5_50",
            payload: None,
        },
        Variant {
            name: "aruco_5x5_100",
            payload: None,
        },
        Variant {
            name: "aruco_5x5_250",
            payload: None,
        },
        Variant {
            name: "aruco_5x5_1000",
            payload: None,
        },
        Variant {
            name: "aruco_6x6_50",
            payload: None,
        },
        Variant {
            name: "aruco_6x6_100",
            payload: None,
        },
        Variant {
            name: "aruco_6x6_250",
            payload: None,
        },
        Variant {
            name: "aruco_6x6_1000",
            payload: None,
        },
        Variant {
            name: "aruco_7x7_50",
            payload: None,
        },
        Variant {
            name: "aruco_7x7_100",
            payload: None,
        },
        Variant {
            name: "aruco_7x7_250",
            payload: None,
        },
        Variant {
            name: "aruco_7x7_1000",
            payload: None,
        },
        Variant {
            name: "aruco_original",
            payload: None,
        },
        Variant {
            name: "aruco_mip_36h12",
            payload: None,
        },
        Variant {
            name: "apriltag_16h5",
            payload: None,
        },
        Variant {
            name: "apriltag_25h9",
            payload: None,
        },
        Variant {
            name: "apriltag_36h10",
            payload: None,
        },
        Variant {
            name: "apriltag_36h11",
            payload: None,
        },
    ]);
}

impl Dictionary {
    /// Ordered list of all supported tag family names (`one_of:...`) exported
    /// in Daedalus `PortRule::policy` so hosts and UIs can populate a family
    /// dropdown directly from plugin declarations.
    pub const CHOICES_POLICY: &'static str = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12";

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

    /// The variant's stable `&'static str` name (`"apriltag_36h11"`, `"aruco_4x4_50"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Aruco4x4_50 => "aruco_4x4_50",
            Self::Aruco4x4_100 => "aruco_4x4_100",
            Self::Aruco4x4_250 => "aruco_4x4_250",
            Self::Aruco4x4_1000 => "aruco_4x4_1000",
            Self::Aruco5x5_50 => "aruco_5x5_50",
            Self::Aruco5x5_100 => "aruco_5x5_100",
            Self::Aruco5x5_250 => "aruco_5x5_250",
            Self::Aruco5x5_1000 => "aruco_5x5_1000",
            Self::Aruco6x6_50 => "aruco_6x6_50",
            Self::Aruco6x6_100 => "aruco_6x6_100",
            Self::Aruco6x6_250 => "aruco_6x6_250",
            Self::Aruco6x6_1000 => "aruco_6x6_1000",
            Self::Aruco7x7_50 => "aruco_7x7_50",
            Self::Aruco7x7_100 => "aruco_7x7_100",
            Self::Aruco7x7_250 => "aruco_7x7_250",
            Self::Aruco7x7_1000 => "aruco_7x7_1000",
            Self::ArucoOriginal => "aruco_original",
            Self::ArucoMip36h12 => "aruco_mip_36h12",
            Self::AprilTag16h5 => "apriltag_16h5",
            Self::AprilTag25h9 => "apriltag_25h9",
            Self::AprilTag36h10 => "apriltag_36h10",
            Self::AprilTag36h11 => "apriltag_36h11",
        }
    }

    /// The variant's stable name (`aruco_4x4_50`).
    pub fn name(self) -> String {
        self.as_str().to_owned()
    }

    /// Parses canonical names (`apriltag_36h11`, `aruco_4x4_50`) and short
    /// dropdown aliases (`36h11`, `16h5`, `25h9`, `36h10`, `tag36h11`,
    /// `4x4_50`, `5x5_50`, `6x6_50`, `7x7_50`, etc.), case-insensitively.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "aruco_4x4_50" | "aruco4x4_50" | "4x4_50" => Some(Self::Aruco4x4_50),
            "aruco_4x4_100" | "aruco4x4_100" | "4x4_100" => Some(Self::Aruco4x4_100),
            "aruco_4x4_250" | "aruco4x4_250" | "4x4_250" => Some(Self::Aruco4x4_250),
            "aruco_4x4_1000" | "aruco4x4_1000" | "4x4_1000" => Some(Self::Aruco4x4_1000),
            "aruco_5x5_50" | "aruco5x5_50" | "5x5_50" => Some(Self::Aruco5x5_50),
            "aruco_5x5_100" | "aruco5x5_100" | "5x5_100" => Some(Self::Aruco5x5_100),
            "aruco_5x5_250" | "aruco5x5_250" | "5x5_250" => Some(Self::Aruco5x5_250),
            "aruco_5x5_1000" | "aruco5x5_1000" | "5x5_1000" => Some(Self::Aruco5x5_1000),
            "aruco_6x6_50" | "aruco6x6_50" | "6x6_50" => Some(Self::Aruco6x6_50),
            "aruco_6x6_100" | "aruco6x6_100" | "6x6_100" => Some(Self::Aruco6x6_100),
            "aruco_6x6_250" | "aruco6x6_250" | "6x6_250" => Some(Self::Aruco6x6_250),
            "aruco_6x6_1000" | "aruco6x6_1000" | "6x6_1000" => Some(Self::Aruco6x6_1000),
            "aruco_7x7_50" | "aruco7x7_50" | "7x7_50" => Some(Self::Aruco7x7_50),
            "aruco_7x7_100" | "aruco7x7_100" | "7x7_100" => Some(Self::Aruco7x7_100),
            "aruco_7x7_250" | "aruco7x7_250" | "7x7_250" => Some(Self::Aruco7x7_250),
            "aruco_7x7_1000" | "aruco7x7_1000" | "7x7_1000" => Some(Self::Aruco7x7_1000),
            "aruco_original" | "arucooriginal" | "original" => Some(Self::ArucoOriginal),
            "aruco_mip_36h12" | "arucomip36h12" | "mip_36h12" | "36h12" => {
                Some(Self::ArucoMip36h12)
            }
            "apriltag_16h5" | "apriltag16h5" | "tag16h5" | "16h5" => Some(Self::AprilTag16h5),
            "apriltag_25h9" | "apriltag25h9" | "tag25h9" | "25h9" => Some(Self::AprilTag25h9),
            "apriltag_36h10" | "apriltag36h10" | "tag36h10" | "36h10" => Some(Self::AprilTag36h10),
            "apriltag_36h11" | "apriltag36h11" | "tag36h11" | "36h11" => Some(Self::AprilTag36h11),
            _ => None,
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

impl FromLiteral for Dictionary {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected a dictionary name string",
                ));
            }
        };
        Self::parse(name).ok_or_else(|| {
            TypeError::new(Code::InvalidLiteral, "unknown Dictionary variant")
        })
    }
}

/// How the decoder reads each bit cell and picks its threshold
/// (`BitGridSampleMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:aruco_sampler")]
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

impl FromLiteral for Sampler {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected a sampler name string",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "point" => Ok(Self::Point),
            "cross5_mean" | "cross5mean" => Ok(Self::Cross5Mean),
            "mean3x3" => Ok(Self::Mean3x3),
            "mean3x3_otsu" | "mean3x3otsu" => Ok(Self::Mean3x3Otsu),
            "mean3x3_border_adaptive" | "mean3x3borderadaptive" => Ok(Self::Mean3x3BorderAdaptive),
            "mean3x3_border_sweep3" | "mean3x3bordersweep3" => Ok(Self::Mean3x3BorderSweep3),
            "mean3x3_minmax" | "mean3x3minmax" => Ok(Self::Mean3x3MinMax),
            "mean3x3_threshold_sweep5" | "mean3x3thresholdsweep5" => {
                Ok(Self::Mean3x3ThresholdSweep5)
            }
            "mean3x3_threshold_sweep7" | "mean3x3thresholdsweep7" => {
                Ok(Self::Mean3x3ThresholdSweep7)
            }
            "mean3x3_best_hamming" | "mean3x3besthamming" => Ok(Self::Mean3x3BestHamming),
            "mean3x3_best_hamming_perspective" | "mean3x3besthammingperspective" => {
                Ok(Self::Mean3x3BestHammingPerspective)
            }
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown Sampler variant",
            )),
        }
    }
}

/// When a missed track brings on a full search (`eidos_temporal::LossSearch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:loss_search")]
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

impl FromLiteral for LossSearch {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected a loss search policy string",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "off" => Ok(Self::Off),
            "next_frame" | "nextframe" => Ok(Self::NextFrame),
            "same_frame" | "sameframe" => Ok(Self::SameFrame),
            "recover" => Ok(Self::Recover),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown LossSearch variant",
            )),
        }
    }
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
