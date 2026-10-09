//! FastEdge 36h11 acceptance guards: the size, contrast and correction checks
//! on the recorded test video's rejected detections and on the small tags it
//! must keep. The crops are 160x160 raw 8-bit luma taken from the recorded
//! test video (frame 735 at (162, 0), frame 569 at (0, 137), frame 1154 at
//! (0, 95)); the corners are FastEdge's output on the full frame, in crop
//! coordinates.

use crate::fastedge_decode_guards::{
    FASTEDGE_36H11_DECODE_GUARDS, FastedgeDecodeGate, quad_contrast, quad_contrast_passes,
    quad_side_passes,
};
use crate::{ArucoDictionaryKind, dictionary};
use eidos_geometry::PointI;

/// Frame 735 (0-based), id 380 at hamming 3 in the full frame: its interior
/// is nearly uniform, so only the interior-spread check rejects it.
const NEGATIVE_CROP: &[u8] =
    include_bytes!("../../../../testing/fastedge_36h11/neg_f735_id380_160.pgm");
const NEGATIVE_CORNERS: [PointI; 4] = [
    PointI { x: 58, y: 54 },
    PointI { x: 62, y: 27 },
    PointI { x: 103, y: 22 },
    PointI { x: 98, y: 57 },
];

/// Frame 569 (0-based), id 16 at hamming 1 in the full frame: a real tag.
const POSITIVE_16_CROP: &[u8] =
    include_bytes!("../../../../testing/fastedge_36h11/pos_f569_id16_160.pgm");
const POSITIVE_16_CORNERS: [PointI; 4] = [
    PointI { x: 40, y: 80 },
    PointI { x: 10, y: 82 },
    PointI { x: 14, y: 44 },
    PointI { x: 45, y: 46 },
];

/// Frame 1154 (0-based), id 11 at hamming 2 in the full frame: a real tag.
const POSITIVE_11_CROP: &[u8] =
    include_bytes!("../../../../testing/fastedge_36h11/pos_f1154_id11_160.pgm");
const POSITIVE_11_CORNERS: [PointI; 4] = [
    PointI { x: 31, y: 80 },
    PointI { x: 2, y: 85 },
    PointI { x: 4, y: 46 },
    PointI { x: 32, y: 44 },
];

/// Frame 859 (0-based), id 84 at hamming 3 in the full frame: a frame-sized
/// quad (mean side about 475 px on a 1280x800 frame).
const FRAME_SIZED_CORNERS: [PointI; 4] = [
    PointI { x: 1161, y: 448 },
    PointI { x: 568, y: 527 },
    PointI { x: 660, y: 122 },
    PointI { x: 1268, y: 193 },
];

const CROP_SIZE: usize = 160;
const FRAME: (usize, usize) = (1280, 800);

/// Pixels of a binary P5 PGM crop.
fn pgm_pixels(bytes: &[u8]) -> &[u8] {
    let mut newlines = 0;
    for (i, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            newlines += 1;
            if newlines == 3 {
                return &bytes[i + 1..];
            }
        }
    }
    panic!("PGM header has no pixel data");
}

fn guards() -> FastedgeDecodeGate {
    FastedgeDecodeGate::for_dictionary(
        FASTEDGE_36H11_DECODE_GUARDS,
        dictionary(ArucoDictionaryKind::AprilTag36h11),
    )
}

#[test]
fn frame_sized_quad_fails_the_side_guard() {
    let guards = guards().guards;
    assert!(!quad_side_passes(
        &FRAME_SIZED_CORNERS,
        FRAME.0,
        FRAME.1,
        guards
    ));
    // The small real tags pass the same check.
    assert!(quad_side_passes(
        &POSITIVE_16_CORNERS,
        FRAME.0,
        FRAME.1,
        guards
    ));
    assert!(quad_side_passes(
        &POSITIVE_11_CORNERS,
        FRAME.0,
        FRAME.1,
        guards
    ));
}

#[test]
fn blank_interior_fails_the_contrast_guard() {
    let guards = guards().guards;
    let contrast = quad_contrast(
        pgm_pixels(NEGATIVE_CROP),
        CROP_SIZE,
        CROP_SIZE,
        NEGATIVE_CORNERS,
    );
    // The border stands out from the quiet zone, so the border check alone
    // would pass it. The interior is nearly flat, which the spread check rejects.
    assert!(contrast.border_delta >= guards.min_border_delta);
    assert!(
        contrast.interior_std * 1000.0
            < guards.min_interior_spread_per_mille as f32 * contrast.range
    );
    assert!(!quad_contrast_passes(&contrast, guards));
}

#[test]
fn real_tags_pass_the_contrast_guard() {
    let guards = guards().guards;
    for (crop, corners) in [
        (POSITIVE_16_CROP, POSITIVE_16_CORNERS),
        (POSITIVE_11_CROP, POSITIVE_11_CORNERS),
    ] {
        let contrast = quad_contrast(pgm_pixels(crop), CROP_SIZE, CROP_SIZE, corners);
        assert!(quad_contrast_passes(&contrast, guards), "{contrast:?}");
    }
}

#[test]
fn thirty_six_h11_correction_limit_is_sixty_percent_of_five() {
    assert_eq!(guards().max_correction_bits, 3);
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    assert_eq!(dict.max_correction_bits, 5);
}
