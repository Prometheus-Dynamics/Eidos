use crate::{KnownMarkerDictionary, KnownMarkerSpec};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn known_marker_value(spec: KnownMarkerSpec, x: usize, y: usize) -> u8 {
    let Some(bytes) = known_marker_bytes(spec.dictionary, spec.id, spec.rotation) else {
        return spec.black;
    };
    let size = known_marker_size(spec.dictionary) as usize;
    if x >= size || y >= size {
        return spec.black;
    }
    let index = y * size + x;
    if bytes[index / 8] & (1 << (7 - (index % 8))) != 0 {
        spec.white
    } else {
        spec.black
    }
}

fn known_marker_size(dictionary: KnownMarkerDictionary) -> u8 {
    match dictionary {
        KnownMarkerDictionary::Aruco4x4_50 => 4,
    }
}

fn known_marker_bytes(dictionary: KnownMarkerDictionary, id: u32, rotation: u8) -> Option<[u8; 2]> {
    let rotations = match (dictionary, id) {
        (KnownMarkerDictionary::Aruco4x4_50, 11) => [[17, 167], [211, 18], [229, 136], [72, 203]],
        (KnownMarkerDictionary::Aruco4x4_50, 22) => [[204, 213], [48, 254], [171, 51], [127, 12]],
        _ => return None,
    };
    rotations.get(rotation as usize).copied()
}
