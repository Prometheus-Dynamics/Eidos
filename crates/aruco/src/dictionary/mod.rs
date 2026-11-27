use crate::{
    ArucoDetectorBoundary, ArucoDictionary, ArucoDictionaryKind, ArucoMarker, CorrectionPolicy,
    DictionaryCollision, DictionaryLookupEntry, DictionaryLookupTable, DictionaryValidationReport,
    MarkerMetadata,
};
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ArucoDictionary {
    pub(crate) fn marker_iter(&self) -> impl Iterator<Item = &ArucoMarker> {
        self.marker_chunks.iter().flat_map(|chunk| chunk.iter())
    }

    pub(crate) fn marker_len(&self) -> usize {
        self.marker_chunks.iter().map(|chunk| chunk.len()).sum()
    }

    pub fn correction_policy(&self) -> CorrectionPolicy {
        CorrectionPolicy {
            max_correction_bits: self.max_correction_bits,
            inclusive: true,
        }
    }

    pub fn marker_metadata(&self, id: u32) -> Option<MarkerMetadata> {
        self.marker_iter()
            .any(|marker| marker.id == id)
            .then_some(MarkerMetadata {
                id,
                marker_size: self.marker_size,
                payload_bits: u16::from(self.marker_size) * u16::from(self.marker_size),
                border_bits: 1,
            })
    }

    pub fn validate(&self) -> DictionaryValidationReport {
        let mut seen_ids = BTreeSet::new();
        let mut duplicate_ids = Vec::new();
        let mut seen_bytes: Vec<([u8; 7], u32, u8)> = Vec::new();
        let mut collisions = Vec::new();
        let byte_count = packed_marker_bytes(self.marker_size);
        for marker in self.marker_iter() {
            if !seen_ids.insert(marker.id) {
                duplicate_ids.push(marker.id);
            }
            for (rotation, bytes) in marker.rotations.iter().enumerate() {
                for (existing, lhs_id, lhs_rotation) in &seen_bytes {
                    if existing[..byte_count] == bytes[..byte_count] {
                        collisions.push(DictionaryCollision {
                            lhs_id: *lhs_id,
                            lhs_rotation: *lhs_rotation,
                            rhs_id: marker.id,
                            rhs_rotation: rotation as u8,
                        });
                    }
                }
                seen_bytes.push((*bytes, marker.id, rotation as u8));
            }
        }
        duplicate_ids.sort_unstable();
        duplicate_ids.dedup();
        DictionaryValidationReport {
            kind: self.kind,
            declared_marker_count: self.marker_count,
            actual_marker_count: self.marker_len(),
            marker_size: self.marker_size,
            duplicate_ids,
            collisions,
        }
    }

    pub fn compact_lookup_table(&self) -> DictionaryLookupTable {
        let byte_count = packed_marker_bytes(self.marker_size);
        let mut entries = Vec::with_capacity(self.marker_len().saturating_mul(4));
        for marker in self.marker_iter() {
            for (rotation, bytes) in marker.rotations.iter().enumerate() {
                entries.push(DictionaryLookupEntry {
                    id: marker.id,
                    rotation: rotation as u8,
                    bytes: *bytes,
                });
            }
        }
        DictionaryLookupTable {
            marker_size: self.marker_size,
            byte_count,
            entries,
        }
    }
}

impl DictionaryValidationReport {
    pub fn is_valid(&self) -> bool {
        self.declared_marker_count == self.actual_marker_count
            && self.duplicate_ids.is_empty()
            && self.collisions.is_empty()
    }
}

pub fn detector_boundary() -> ArucoDetectorBoundary {
    ArucoDetectorBoundary::PrimitiveOnly
}

pub fn dictionary(kind: ArucoDictionaryKind) -> &'static ArucoDictionary {
    match kind {
        ArucoDictionaryKind::Aruco4x4_50 => &crate::dictionaries::DICT_4X4_50,
        ArucoDictionaryKind::Aruco4x4_100 => &crate::dictionaries::DICT_4X4_100,
        ArucoDictionaryKind::Aruco4x4_250 => &crate::dictionaries::DICT_4X4_250,
        ArucoDictionaryKind::Aruco4x4_1000 => &crate::dictionaries::DICT_4X4_1000,
        ArucoDictionaryKind::Aruco5x5_50 => &crate::dictionaries::DICT_5X5_50,
        ArucoDictionaryKind::Aruco5x5_100 => &crate::dictionaries::DICT_5X5_100,
        ArucoDictionaryKind::Aruco5x5_250 => &crate::dictionaries::DICT_5X5_250,
        ArucoDictionaryKind::Aruco5x5_1000 => &crate::dictionaries::DICT_5X5_1000,
        ArucoDictionaryKind::Aruco6x6_50 => &crate::dictionaries::DICT_6X6_50,
        ArucoDictionaryKind::Aruco6x6_100 => &crate::dictionaries::DICT_6X6_100,
        ArucoDictionaryKind::Aruco6x6_250 => &crate::dictionaries::DICT_6X6_250,
        ArucoDictionaryKind::Aruco6x6_1000 => &crate::dictionaries::DICT_6X6_1000,
        ArucoDictionaryKind::Aruco7x7_50 => &crate::dictionaries::DICT_7X7_50,
        ArucoDictionaryKind::Aruco7x7_100 => &crate::dictionaries::DICT_7X7_100,
        ArucoDictionaryKind::Aruco7x7_250 => &crate::dictionaries::DICT_7X7_250,
        ArucoDictionaryKind::Aruco7x7_1000 => &crate::dictionaries::DICT_7X7_1000,
        ArucoDictionaryKind::ArucoOriginal => &crate::dictionaries::DICT_ARUCO_ORIGINAL,
        ArucoDictionaryKind::ArucoMip36h12 => &crate::dictionaries::DICT_ARUCO_MIP_36H12,
        ArucoDictionaryKind::AprilTag16h5 => &crate::dictionaries::DICT_APRILTAG_16H5,
        ArucoDictionaryKind::AprilTag25h9 => &crate::dictionaries::DICT_APRILTAG_25H9,
        ArucoDictionaryKind::AprilTag36h10 => &crate::dictionaries::DICT_APRILTAG_36H10,
        ArucoDictionaryKind::AprilTag36h11 => &crate::dictionaries::DICT_APRILTAG_36H11,
    }
}

pub fn hamming_bytes(lhs: [u8; 7], rhs: [u8; 7], byte_count: usize) -> u8 {
    lhs.iter()
        .zip(rhs.iter())
        .take(byte_count)
        .map(|(l, r)| (l ^ r).count_ones() as u8)
        .sum()
}

pub(crate) fn packed_marker_bytes(marker_size: u8) -> usize {
    (marker_size as usize * marker_size as usize).div_ceil(8)
}

pub(crate) fn integer_sqrt(value: usize) -> usize {
    (value as f64).sqrt() as usize
}
