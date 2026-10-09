#![cfg(feature = "rayon")]
//! Run with `cargo test -p eidos-aruco --features rayon`: FastEdge's preset
//! uses the rayon path, and the default build decodes these crops differently.

//! FastEdge on the AprilTag 36h11 path, end to end: a small crop from the
//! recorded test video with a low-contrast interior (a rejected detection)
//! must report nothing, and the real tags in the crops must still decode.
//! The env defaults are installed the way the FastEdge entry point installs
//! them, so the test runs the configuration that produced the video
//! measurements.

use std::sync::{Arc, Once};

use eidos_aruco::{ArucoDictionaryKind, LiveFastedgeDetector};

const NEGATIVE_CROP: &[u8] =
    include_bytes!("../../../testing/fastedge_36h11/neg_f735_id380_160.pgm");
const POSITIVE_16_CROP: &[u8] =
    include_bytes!("../../../testing/fastedge_36h11/pos_f569_id16_160.pgm");
const POSITIVE_11_CROP: &[u8] =
    include_bytes!("../../../testing/fastedge_36h11/pos_f1154_id11_160.pgm");

fn install_env_defaults() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(eidos_fastedge_env::install_live_fastedge_env_defaults);
}

/// Width, height and pixels of a binary P5 PGM.
fn parse_pgm(bytes: &[u8]) -> (usize, usize, &[u8]) {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while fields.len() < 4 {
        let byte = bytes[i];
        if byte.is_ascii_whitespace() {
            if i > start {
                fields.push(std::str::from_utf8(&bytes[start..i]).expect("pgm header"));
            }
            start = i + 1;
        }
        i += 1;
    }
    let width: usize = fields[1].parse().expect("width");
    let height: usize = fields[2].parse().expect("height");
    (width, height, &bytes[i..])
}

/// `(id, hamming)` of every detection FastEdge reports on a PGM crop.
fn fastedge_36h11_detections(pgm: &[u8]) -> Vec<(u32, u8)> {
    install_env_defaults();
    let (width, height, pixels) = parse_pgm(pgm);
    assert_eq!(pixels.len(), width * height);
    let mut detector = LiveFastedgeDetector::new_current_reviewed(
        width,
        height,
        ArucoDictionaryKind::AprilTag36h11,
    )
    .expect("detector");
    let output = detector
        .detect_luma_arc(Arc::from(pixels.to_vec()))
        .expect("detect");
    output
        .detections
        .items
        .iter()
        .map(|detection| (detection.id, detection.hamming_distance))
        .collect()
}

#[test]
fn low_contrast_frame_735_quad_is_not_reported() {
    let found = fastedge_36h11_detections(NEGATIVE_CROP);
    assert!(found.is_empty(), "reported {found:?}");
}

#[test]
fn real_tag_frame_569_id_16_still_decodes() {
    let found = fastedge_36h11_detections(POSITIVE_16_CROP);
    assert!(found.iter().any(|&(id, _)| id == 16), "found {found:?}");
}

#[test]
fn real_tag_frame_1154_id_11_still_decodes() {
    let found = fastedge_36h11_detections(POSITIVE_11_CROP);
    assert!(found.iter().any(|&(id, _)| id == 11), "found {found:?}");
}
