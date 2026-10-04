//! Config enums of the ArUco nodes.

use eidos_aruco::{ArucoDictionaryKind, BitGridSampleMode};

use crate::config::config_enum;

config_enum! {
    /// Marker dictionary: the ArUco families and the AprilTag families,
    /// which the same stages decode (AprilTag markers are dictionaries of
    /// the same square-marker pipeline).
    pub enum Dictionary: "eidos:aruco_dictionary" {
        Aruco4x4_50 = "aruco_4x4_50",
        Aruco4x4_100 = "aruco_4x4_100",
        Aruco4x4_250 = "aruco_4x4_250",
        Aruco4x4_1000 = "aruco_4x4_1000",
        Aruco5x5_50 = "aruco_5x5_50",
        Aruco5x5_100 = "aruco_5x5_100",
        Aruco5x5_250 = "aruco_5x5_250",
        Aruco5x5_1000 = "aruco_5x5_1000",
        Aruco6x6_50 = "aruco_6x6_50",
        Aruco6x6_100 = "aruco_6x6_100",
        Aruco6x6_250 = "aruco_6x6_250",
        Aruco6x6_1000 = "aruco_6x6_1000",
        Aruco7x7_50 = "aruco_7x7_50",
        Aruco7x7_100 = "aruco_7x7_100",
        Aruco7x7_250 = "aruco_7x7_250",
        Aruco7x7_1000 = "aruco_7x7_1000",
        ArucoOriginal = "aruco_original",
        ArucoMip36h12 = "aruco_mip_36h12",
        AprilTag16h5 = "apriltag_16h5",
        AprilTag25h9 = "apriltag_25h9",
        AprilTag36h10 = "apriltag_36h10",
        AprilTag36h11 = "apriltag_36h11",
    }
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

    /// Whether this is one of the AprilTag families.
    pub fn is_apriltag(self) -> bool {
        matches!(
            self,
            Self::AprilTag16h5 | Self::AprilTag25h9 | Self::AprilTag36h10 | Self::AprilTag36h11
        )
    }
}

config_enum! {
    /// How the decoder reads each bit cell and picks its threshold
    /// (`BitGridSampleMode`).
    pub enum Sampler: "eidos:aruco_sampler" {
        /// One pixel per cell against `threshold`.
        Point = "point",
        /// Mean of a five-pixel cross per cell against `threshold`.
        Cross5Mean = "cross5_mean",
        /// 3x3 mean per cell against `threshold`.
        Mean3x3 = "mean3x3",
        /// 3x3 mean per cell, thresholded per quad with Otsu over the whole
        /// grid. The default.
        Mean3x3Otsu = "mean3x3_otsu",
        Mean3x3BorderAdaptive = "mean3x3_border_adaptive",
        Mean3x3BorderSweep3 = "mean3x3_border_sweep3",
        Mean3x3MinMax = "mean3x3_minmax",
        Mean3x3ThresholdSweep5 = "mean3x3_threshold_sweep5",
        Mean3x3ThresholdSweep7 = "mean3x3_threshold_sweep7",
        /// Best-Hamming threshold sweep; keep validation on with small
        /// dictionaries.
        Mean3x3BestHamming = "mean3x3_best_hamming",
        Mean3x3BestHammingPerspective = "mean3x3_best_hamming_perspective",
    }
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
