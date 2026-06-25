use crate::{
    ArucoDetection2d, ArucoDictionaryKind, ArucoQuad, BitGrid, DetectionGridEvidenceScore,
    FastFalsePositiveGateConfig, detection_border_contrast_passes,
    detection_grid_evidence_gate_passes, detection_grid_evidence_prefer,
    detection_grid_evidence_score, detection_grid_evidence_weak_rejects,
    detection_outer_border_contrast_passes, dictionary, fast_false_positive_gate_rejects_detection,
    fast_fp_expected_grid_evidence_is_weak, fast_fp_hamming_corrected_grid_evidence_passes,
    fast_fp_outer_border_delta, lookup_marker_bytes, marker_bit,
    near_frame_partial_rejects_detection, variant_grid_evidence_passes,
};
use eidos_geometry::{PointI, point_quad_i_frame_border_margin};

const CELL: usize = 5;
const GRID: usize = 6;
const IMAGE_SIDE: usize = GRID * CELL;

#[test]
fn grid_evidence_scores_exact_marker_image() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let data = marker_image(&grid);

    let score = detection_grid_evidence_score(&data, IMAGE_SIDE, IMAGE_SIDE, quad(), 0, 0, &lookup);

    assert_eq!(score.total_correct, 36);
    assert_eq!(score.border_correct, 20);
    assert!(score.p10_margin2 > 0);
    assert!(score.median_margin2 > 0);
    assert!(detection_grid_evidence_gate_passes(score, 36, 20, 1, 1));
    assert!(!detection_grid_evidence_weak_rejects(score, 32, 18, 1));
    assert!(fast_fp_hamming_corrected_grid_evidence_passes(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        0,
        0,
        &lookup,
    ));
    assert!(!fast_fp_expected_grid_evidence_is_weak(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        0,
        0,
        &lookup,
    ));
}

#[test]
fn grid_evidence_rejects_flat_or_wrong_lookup_inputs() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let flat = [128u8; IMAGE_SIDE * IMAGE_SIDE];

    let score = detection_grid_evidence_score(&flat, IMAGE_SIDE, IMAGE_SIDE, quad(), 0, 0, &lookup);
    assert!(score.total_correct < 36);
    assert!(detection_grid_evidence_weak_rejects(score, 36, 20, 1));
    assert_eq!(
        detection_grid_evidence_score(&flat, 0, IMAGE_SIDE, quad(), 0, 0, &lookup),
        DetectionGridEvidenceScore::default(),
    );
    assert_eq!(lookup_marker_bytes(&lookup, u32::MAX, 0), None);
}

#[test]
fn variant_grid_evidence_gate_preserves_lenient_unknown_lookup_behavior() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let data = marker_image(&grid);
    let flat = [128u8; IMAGE_SIDE * IMAGE_SIDE];

    assert!(variant_grid_evidence_passes(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        0,
        0,
        &lookup,
        36,
        20,
    ));
    assert!(!variant_grid_evidence_passes(
        &flat,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        0,
        0,
        &lookup,
        36,
        20,
    ));
    assert!(variant_grid_evidence_passes(
        &flat,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        u32::MAX,
        0,
        &lookup,
        36,
        20,
    ));
}

#[test]
fn grid_evidence_prefer_uses_hamming_then_score_rank() {
    let base = detection(1, 0, 0);
    let corrected = detection(1, 0, 1);
    let weak = DetectionGridEvidenceScore {
        total_correct: 30,
        border_correct: 16,
        p10_margin2: 1,
        median_margin2: 2,
    };
    let strong = DetectionGridEvidenceScore {
        total_correct: 36,
        border_correct: 20,
        p10_margin2: 100,
        median_margin2: 200,
    };

    assert!(detection_grid_evidence_prefer(
        base, weak, corrected, strong
    ));
    assert!(detection_grid_evidence_prefer(base, strong, base, weak));
    assert!(!detection_grid_evidence_prefer(base, weak, base, strong));
}

#[test]
fn marker_bit_reads_payload_msb_first() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let bytes = lookup_marker_bytes(&lookup, 0, 0).expect("marker bytes");
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");

    for y in 0..4 {
        for x in 0..4 {
            let index = y * 4 + x;
            assert_eq!(marker_bit(bytes, index), grid.bit(x, y));
        }
    }
}

#[test]
fn border_contrast_helpers_score_marker_edges() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let data = marker_image(&grid);

    assert!(detection_border_contrast_passes(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        100,
    ));
    assert!(!detection_border_contrast_passes(
        &[128u8; IMAGE_SIDE * IMAGE_SIDE],
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        1,
    ));
}

#[test]
fn outer_border_delta_samples_outside_quad() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let (data, quad) = padded_marker_image(&grid);

    assert!(fast_fp_outer_border_delta(&data, 40, 40, quad) > 100.0);
    assert!(detection_outer_border_contrast_passes(
        &data, 40, 40, quad, 100,
    ));
    assert!(!detection_outer_border_contrast_passes(
        &[0u8; 40 * 40],
        40,
        40,
        quad,
        1,
    ));
}

#[test]
fn frame_margin_and_near_frame_partial_rejection_are_geometry_only() {
    let interior = quad();
    assert_eq!(
        point_quad_i_frame_border_margin(interior.corners, IMAGE_SIDE, IMAGE_SIDE),
        0
    );

    let near_top = ArucoQuad {
        corners: [
            PointI { x: 30, y: 0 },
            PointI { x: 70, y: 1 },
            PointI { x: 71, y: 4 },
            PointI { x: 29, y: 3 },
        ],
    };
    assert!(near_frame_partial_rejects_detection(
        100, 100, near_top, 5, 1_000.0, 10.0, 10.0, 2.0,
    ));
    assert!(!near_frame_partial_rejects_detection(
        100, 100, interior, 5, 1_000.0, 10.0, 10.0, 2.0,
    ));
}

#[test]
fn fast_false_positive_gate_uses_explicit_config() {
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let lookup = dictionary.compact_lookup_table();
    let grid = BitGrid::from_marker(dictionary, 0, 0).expect("grid");
    let data = marker_image(&grid);

    assert!(!fast_false_positive_gate_rejects_detection(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        quad(),
        0,
        0,
        0,
        &lookup,
        &fast_fp_config(),
    ));
    assert!(fast_false_positive_gate_rejects_detection(
        &data,
        IMAGE_SIDE,
        IMAGE_SIDE,
        tiny_quad(),
        0,
        0,
        0,
        &lookup,
        &fast_fp_config(),
    ));
}

fn marker_image(grid: &BitGrid) -> [u8; IMAGE_SIDE * IMAGE_SIDE] {
    let mut data = [0u8; IMAGE_SIDE * IMAGE_SIDE];
    for gy in 0..GRID {
        for gx in 0..GRID {
            let value = if gx == 0 || gy == 0 || gx + 1 == GRID || gy + 1 == GRID {
                0
            } else if grid.bit(gx - 1, gy - 1) {
                255
            } else {
                0
            };
            for y in gy * CELL..(gy + 1) * CELL {
                for x in gx * CELL..(gx + 1) * CELL {
                    data[y * IMAGE_SIDE + x] = value;
                }
            }
        }
    }
    data
}

fn fast_fp_config() -> FastFalsePositiveGateConfig {
    FastFalsePositiveGateConfig {
        min_poly_area: 100.0,
        right_edge_partial_margin: 5,
        reject_narrow_top_partial: true,
        narrow_top_partial_margin: 6,
        narrow_top_partial_max_center_frac: 0.055,
        narrow_top_partial_min_aspect: 2.50,
        narrow_top_partial_max_poly_area: 6_800.0,
        narrow_top_partial_max_bbox_area: 9_000.0,
        sliver_grid_evidence_gate: false,
        sliver_grid_min_diag_ratio: 2.0,
        sliver_grid_min_bbox_area: 5_000.0,
        sliver_grid_max_bbox_area: 20_000.0,
        sliver_grid_min_total: 32,
        sliver_grid_min_border: 18,
        sliver_grid_min_p10_margin2: 0,
        sliver_grid_min_median_margin2: i16::MIN,
    }
}

fn padded_marker_image(grid: &BitGrid) -> (Vec<u8>, ArucoQuad) {
    let mut data = vec![255u8; 40 * 40];
    let offset = 5usize;
    for gy in 0..GRID {
        for gx in 0..GRID {
            let value = if gx == 0 || gy == 0 || gx + 1 == GRID || gy + 1 == GRID {
                0
            } else if grid.bit(gx - 1, gy - 1) {
                255
            } else {
                0
            };
            for y in offset + gy * CELL..offset + (gy + 1) * CELL {
                for x in offset + gx * CELL..offset + (gx + 1) * CELL {
                    data[y * 40 + x] = value;
                }
            }
        }
    }
    (
        data,
        ArucoQuad {
            corners: [
                PointI { x: 5, y: 5 },
                PointI { x: 34, y: 5 },
                PointI { x: 34, y: 34 },
                PointI { x: 5, y: 34 },
            ],
        },
    )
}

fn tiny_quad() -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 5, y: 0 },
            PointI { x: 5, y: 5 },
            PointI { x: 0, y: 5 },
        ],
    }
}

fn quad() -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI {
                x: IMAGE_SIDE as i32 - 1,
                y: 0,
            },
            PointI {
                x: IMAGE_SIDE as i32 - 1,
                y: IMAGE_SIDE as i32 - 1,
            },
            PointI {
                x: 0,
                y: IMAGE_SIDE as i32 - 1,
            },
        ],
    }
}

fn detection(id: u32, rotation: u8, hamming_distance: u8) -> ArucoDetection2d {
    ArucoDetection2d {
        id,
        rotation,
        hamming_distance,
        quad: quad(),
    }
}
