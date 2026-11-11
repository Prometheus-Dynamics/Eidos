use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, DetectionDedupMeta,
    LatticeExtrapolatedQuadConfig, QuadDedupConfig, append_lattice_extrapolated_detection_quads,
    dedup_detections_after_decode_cached, dedup_detections_after_decode_cached_with_scratch,
    dedup_detections_prefer_first, dedup_detections_spatial_local,
    dedup_overlapping_detections_prefer_first_any_id, dedup_quads_spatial_local,
    detections_likely_share_physical_tag, filter_variant_detections_by_support,
    filter_variant_quads_not_near_detections_with_scratch, variant_detections_support_each_other,
};
use eidos_geometry::PointI;

#[test]
fn cached_dedup_removes_nearby_same_id_duplicate_and_reuses_scratch() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(7, 0, quad_at(10, 10, 10)),
            detection(7, 1, quad_at(12, 11, 10)),
            detection(8, 0, quad_at(80, 10, 10)),
        ],
    };
    let mut scratch = Vec::<DetectionDedupMeta>::with_capacity(8);
    let scratch_capacity = scratch.capacity();

    dedup_detections_after_decode_cached_with_scratch(&mut detections, false, &mut scratch);

    assert_eq!(detections.items.len(), 2);
    assert_eq!(detections.items[0].id, 7);
    assert_eq!(detections.items[0].hamming_distance, 0);
    assert_eq!(detections.items[1].id, 8);
    assert_eq!(scratch.capacity(), scratch_capacity);
}

#[test]
fn cached_dedup_can_drop_cross_id_overlap_by_hamming_score() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(7, 2, quad_at(10, 10, 12)),
            detection(9, 0, quad_at(11, 11, 12)),
            detection(11, 0, quad_at(90, 10, 12)),
        ],
    };

    dedup_detections_after_decode_cached(&mut detections, true);

    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![9, 11]
    );
}

#[test]
fn spatial_local_dedup_prefers_larger_detection_and_sorts_by_id() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(20, 0, quad_at(10, 10, 11)),
            detection(10, 0, quad_at(11, 11, 12)),
            detection(30, 0, quad_at(80, 10, 8)),
        ],
    };

    dedup_detections_spatial_local(&mut detections, 4.0, 0.70);

    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![10, 30]
    );
}

#[test]
fn direct_prefer_first_dedup_keeps_first_same_id_near_duplicate() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(7, 1, quad_at(10, 10, 10)),
            detection(7, 0, quad_at(11, 10, 10)),
            detection(8, 0, quad_at(11, 10, 10)),
        ],
    };

    dedup_detections_prefer_first(&mut detections, 4.0, 0.70);

    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| (detection.id, detection.hamming_distance))
            .collect::<Vec<_>>(),
        vec![(7, 1), (8, 0)]
    );
}

#[test]
fn direct_overlap_dedup_prefers_lower_hamming_any_id() {
    let first = quad_at(10, 10, 12);
    let overlapping = quad_at(11, 11, 12);
    assert!(detections_likely_share_physical_tag(first, overlapping));

    let mut detections = ArucoDetections {
        items: vec![
            detection(7, 2, first),
            detection(9, 0, overlapping),
            detection(11, 0, quad_at(90, 10, 12)),
        ],
    };

    dedup_overlapping_detections_prefer_first_any_id(&mut detections);

    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![9, 11]
    );
}

#[test]
fn quad_spatial_dedup_prefers_larger_near_duplicate() {
    let mut quads = ArucoQuads {
        items: vec![quad_at(10, 10, 11), quad_at(9, 9, 13), quad_at(80, 10, 8)],
    };

    dedup_quads_spatial_local(
        &mut quads,
        QuadDedupConfig {
            center_dist_px: 4.0,
            min_area_ratio: 0.70,
            max_corner_dist_px: 8.0,
        },
    );

    assert_eq!(quads.items, vec![quad_at(9, 9, 13), quad_at(80, 10, 8)]);
}

#[test]
fn quad_spatial_dedup_keeps_distinct_or_shape_mismatched_quads() {
    let mut quads = ArucoQuads {
        items: vec![
            quad_at(10, 10, 10),
            quad_at(11, 11, 30),
            quad_at(30, 10, 10),
        ],
    };

    dedup_quads_spatial_local(
        &mut quads,
        QuadDedupConfig {
            center_dist_px: 4.0,
            min_area_ratio: 0.70,
            max_corner_dist_px: 8.0,
        },
    );

    assert_eq!(quads.items.len(), 3);
}

#[test]
fn variant_support_filter_keeps_only_detections_with_near_same_id_support() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(7, 0, quad_at(10, 10, 12)),
            detection(7, 0, quad_at(11, 11, 12)),
            detection(9, 0, quad_at(11, 11, 12)),
            detection(7, 0, quad_at(90, 10, 12)),
        ],
    };

    assert!(variant_detections_support_each_other(
        detections.items[0].quad,
        detections.items[0].id,
        detections.items[1].quad,
        detections.items[1].id,
    ));
    assert!(!variant_detections_support_each_other(
        detections.items[0].quad,
        detections.items[0].id,
        detections.items[2].quad,
        detections.items[2].id,
    ));

    filter_variant_detections_by_support(&mut detections, 2);

    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![7, 7]
    );
    assert_eq!(detections.items[0].quad, quad_at(10, 10, 12));
    assert_eq!(detections.items[1].quad, quad_at(11, 11, 12));
}

#[test]
fn variant_quad_filter_removes_quads_near_zero_hamming_detections_only() {
    let quads = ArucoQuads {
        items: vec![
            quad_at(11, 11, 10),
            quad_at(50, 10, 10),
            quad_at(81, 11, 10),
        ],
    };
    let detections = ArucoDetections {
        items: vec![
            detection(7, 0, quad_at(10, 10, 10)),
            detection(8, 1, quad_at(80, 10, 10)),
        ],
    };
    let mut filtered = ArucoQuads::default();
    let mut centers = Vec::new();

    filter_variant_quads_not_near_detections_with_scratch(
        &quads,
        &detections,
        4.0,
        &mut filtered,
        &mut centers,
    );

    assert_eq!(
        filtered.items,
        vec![quad_at(50, 10, 10), quad_at(81, 11, 10)]
    );
    assert_eq!(centers.len(), 1);
}

#[test]
fn lattice_extrapolation_appends_unique_in_frame_zero_hamming_steps() {
    let detections = ArucoDetections {
        items: vec![
            detection(7, 0, quad_at(20, 10, 10)),
            detection(8, 0, quad_at(40, 10, 10)),
            detection(9, 1, quad_at(60, 10, 10)),
        ],
    };
    let mut quads = ArucoQuads::default();

    append_lattice_extrapolated_detection_quads(
        &detections,
        LatticeExtrapolatedQuadConfig {
            width: 100,
            height: 40,
            min_step_px: 16.0,
            max_step_px: 24.0,
            min_area_ratio: 0.70,
            skip_center_dist_px: 4.0,
            max_quads: 8,
        },
        &mut quads,
    );

    assert_eq!(quads.items, vec![quad_at(60, 10, 10), quad_at(0, 10, 10)]);
}

fn detection(id: u32, hamming_distance: u8, quad: ArucoQuad) -> ArucoDetection2d {
    ArucoDetection2d {
        id,
        rotation: 0,
        hamming_distance,
        quad,
    }
}

fn quad_at(x: i32, y: i32, side: i32) -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x, y },
            PointI { x: x + side, y },
            PointI {
                x: x + side,
                y: y + side,
            },
            PointI { x, y: y + side },
        ],
    }
}
