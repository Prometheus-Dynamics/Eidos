// Generated from OpenCV predefined ArUco dictionaries via cv2.aruco.
// Marker bits are repacked into Eidos BitGrid MSB-first row-major bytes.

use super::{ArucoDictionary, ArucoDictionaryKind};

mod dict_4x4_100;
mod dict_4x4_1000;
mod dict_4x4_250;
mod dict_4x4_50;
mod dict_5x5_100;
mod dict_5x5_1000;
mod dict_5x5_250;
mod dict_5x5_50;
mod dict_6x6_100;
mod dict_6x6_1000;
mod dict_6x6_250;
mod dict_6x6_50;
mod dict_7x7_100;
mod dict_7x7_1000;
mod dict_7x7_250;
mod dict_7x7_50;
mod dict_apriltag_16h5;
mod dict_apriltag_25h9;
mod dict_apriltag_36h10;
mod dict_apriltag_36h11;
mod dict_aruco_mip_36h12;
mod dict_aruco_original;

pub(super) static DICT_4X4_50: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco4x4_50,
    marker_size: 4,
    marker_count: 50,
    max_correction_bits: 1,
    marker_chunks: &[dict_4x4_50::MARKERS],
};

pub(super) static DICT_4X4_100: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco4x4_100,
    marker_size: 4,
    marker_count: 100,
    max_correction_bits: 1,
    marker_chunks: &[dict_4x4_100::MARKERS],
};

pub(super) static DICT_4X4_250: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco4x4_250,
    marker_size: 4,
    marker_count: 250,
    max_correction_bits: 1,
    marker_chunks: &[dict_4x4_250::MARKERS],
};

pub(super) static DICT_4X4_1000: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco4x4_1000,
    marker_size: 4,
    marker_count: 1000,
    max_correction_bits: 0,
    marker_chunks: &[dict_4x4_1000::MARKERS],
};

pub(super) static DICT_5X5_50: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco5x5_50,
    marker_size: 5,
    marker_count: 50,
    max_correction_bits: 3,
    marker_chunks: &[dict_5x5_50::MARKERS],
};

pub(super) static DICT_5X5_100: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco5x5_100,
    marker_size: 5,
    marker_count: 100,
    max_correction_bits: 3,
    marker_chunks: &[dict_5x5_100::MARKERS],
};

pub(super) static DICT_5X5_250: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco5x5_250,
    marker_size: 5,
    marker_count: 250,
    max_correction_bits: 2,
    marker_chunks: &[dict_5x5_250::MARKERS],
};

pub(super) static DICT_5X5_1000: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco5x5_1000,
    marker_size: 5,
    marker_count: 1000,
    max_correction_bits: 2,
    marker_chunks: &[dict_5x5_1000::MARKERS],
};

pub(super) static DICT_6X6_50: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco6x6_50,
    marker_size: 6,
    marker_count: 50,
    max_correction_bits: 6,
    marker_chunks: &[dict_6x6_50::MARKERS],
};

pub(super) static DICT_6X6_100: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco6x6_100,
    marker_size: 6,
    marker_count: 100,
    max_correction_bits: 5,
    marker_chunks: &[dict_6x6_100::MARKERS],
};

pub(super) static DICT_6X6_250: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco6x6_250,
    marker_size: 6,
    marker_count: 250,
    max_correction_bits: 5,
    marker_chunks: &[dict_6x6_250::MARKERS],
};

pub(super) static DICT_6X6_1000: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco6x6_1000,
    marker_size: 6,
    marker_count: 1000,
    max_correction_bits: 4,
    marker_chunks: &[dict_6x6_1000::MARKERS],
};

pub(super) static DICT_7X7_50: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco7x7_50,
    marker_size: 7,
    marker_count: 50,
    max_correction_bits: 9,
    marker_chunks: &[dict_7x7_50::MARKERS],
};

pub(super) static DICT_7X7_100: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco7x7_100,
    marker_size: 7,
    marker_count: 100,
    max_correction_bits: 8,
    marker_chunks: &[dict_7x7_100::MARKERS],
};

pub(super) static DICT_7X7_250: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco7x7_250,
    marker_size: 7,
    marker_count: 250,
    max_correction_bits: 8,
    marker_chunks: &[dict_7x7_250::MARKERS],
};

pub(super) static DICT_7X7_1000: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::Aruco7x7_1000,
    marker_size: 7,
    marker_count: 1000,
    max_correction_bits: 6,
    marker_chunks: &[dict_7x7_1000::MARKERS],
};

pub(super) static DICT_ARUCO_ORIGINAL: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::ArucoOriginal,
    marker_size: 5,
    marker_count: 1024,
    max_correction_bits: 0,
    marker_chunks: &[dict_aruco_original::MARKERS],
};

pub(super) static DICT_ARUCO_MIP_36H12: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::ArucoMip36h12,
    marker_size: 6,
    marker_count: 250,
    max_correction_bits: 12,
    marker_chunks: &[dict_aruco_mip_36h12::MARKERS],
};

pub(super) static DICT_APRILTAG_16H5: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::AprilTag16h5,
    marker_size: 4,
    marker_count: 30,
    max_correction_bits: 0,
    marker_chunks: &[dict_apriltag_16h5::MARKERS],
};

pub(super) static DICT_APRILTAG_25H9: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::AprilTag25h9,
    marker_size: 5,
    marker_count: 35,
    max_correction_bits: 0,
    marker_chunks: &[dict_apriltag_25h9::MARKERS],
};

pub(super) static DICT_APRILTAG_36H10: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::AprilTag36h10,
    marker_size: 6,
    marker_count: 2320,
    max_correction_bits: 0,
    marker_chunks: &[dict_apriltag_36h10::MARKERS],
};

pub(super) static DICT_APRILTAG_36H11: ArucoDictionary = ArucoDictionary {
    kind: ArucoDictionaryKind::AprilTag36h11,
    marker_size: 6,
    marker_count: 587,
    max_correction_bits: 0,
    marker_chunks: &[dict_apriltag_36h11::MARKERS],
};
