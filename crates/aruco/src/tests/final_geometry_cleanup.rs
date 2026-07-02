use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, FinalGeometryCleanupConfig,
    cleanup_final_detection_geometry_with_scratch, quad_is_axis_aligned_bbox_like,
};
use eidos_geometry::PointI;

#[test]
fn final_cleanup_drops_right_edge_partials() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(1, 0, quad_at(94, 36, 4)),
            detection(2, 0, quad_at(20, 20, 12)),
        ],
    };
    let mut scratch = Vec::new();
    let config = FinalGeometryCleanupConfig {
        drop_cross_id_overlap: false,
        drop_multi_containers: false,
        right_edge_max_poly_area: 100.0,
        right_edge_max_bbox_area: 100.0,
        ..FinalGeometryCleanupConfig::default()
    };

    let removed = cleanup_final_detection_geometry_with_scratch(
        &mut detections,
        100,
        100,
        &config,
        &mut scratch,
    );

    assert_eq!(removed, 1);
    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 2);
    assert_eq!(scratch.len(), 2);
}

#[test]
fn final_cleanup_resolves_cross_id_overlap_by_hamming_then_area() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(1, 2, quad_at(10, 10, 20)),
            detection(2, 0, quad_at(11, 11, 20)),
            detection(3, 0, quad_at(60, 10, 12)),
        ],
    };
    let config = FinalGeometryCleanupConfig {
        drop_right_edge_partial: false,
        drop_multi_containers: false,
        cross_id_min_bbox_iou: 0.25,
        cross_id_min_area_ratio: 0.30,
        ..FinalGeometryCleanupConfig::default()
    };

    let removed = cleanup_final_detection_geometry_with_scratch(
        &mut detections,
        100,
        100,
        &config,
        &mut Vec::new(),
    );

    assert_eq!(removed, 1);
    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![2, 3]
    );
}

#[test]
fn final_cleanup_drops_multi_detection_container() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(1, 0, quad_at(10, 10, 70)),
            detection(2, 0, quad_at(20, 20, 8)),
            detection(3, 0, quad_at(55, 55, 8)),
            detection(4, 0, quad_at(90, 10, 6)),
        ],
    };
    let config = FinalGeometryCleanupConfig {
        drop_right_edge_partial: false,
        drop_cross_id_overlap: false,
        container_min_area: 1_000.0,
        container_max_child_area_ratio: 0.20,
        container_min_children: 2,
        ..FinalGeometryCleanupConfig::default()
    };

    let removed = cleanup_final_detection_geometry_with_scratch(
        &mut detections,
        120,
        120,
        &config,
        &mut Vec::new(),
    );

    assert_eq!(removed, 1);
    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![2, 3, 4]
    );
}

#[test]
fn final_cleanup_drops_one_child_side_sliver_container() {
    let mut detections = ArucoDetections {
        items: vec![
            detection(
                1,
                1,
                ArucoQuad {
                    corners: [
                        PointI { x: 62, y: 32 },
                        PointI { x: 98, y: 24 },
                        PointI { x: 83, y: 184 },
                        PointI { x: 23, y: 172 },
                    ],
                },
            ),
            detection(2, 0, quad_at(42, 108, 20)),
            detection(3, 0, quad_at(110, 30, 14)),
        ],
    };
    let config = FinalGeometryCleanupConfig {
        drop_right_edge_partial: false,
        drop_cross_id_overlap: false,
        container_min_area: 1_000.0,
        container_max_child_area_ratio: 0.65,
        container_min_children: 2,
        container_one_child_sliver_min_area: 6_000.0,
        container_one_child_sliver_min_aspect: 3.0,
        ..FinalGeometryCleanupConfig::default()
    };

    let removed = cleanup_final_detection_geometry_with_scratch(
        &mut detections,
        160,
        220,
        &config,
        &mut Vec::new(),
    );

    assert_eq!(removed, 1);
    assert_eq!(
        detections
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![2, 3]
    );
}

#[test]
fn axis_aligned_bbox_like_allows_one_pixel_tolerance() {
    assert!(quad_is_axis_aligned_bbox_like(ArucoQuad {
        corners: [
            PointI { x: 10, y: 10 },
            PointI { x: 31, y: 11 },
            PointI { x: 30, y: 30 },
            PointI { x: 9, y: 29 },
        ],
    }));
    assert!(!quad_is_axis_aligned_bbox_like(ArucoQuad {
        corners: [
            PointI { x: 10, y: 10 },
            PointI { x: 31, y: 13 },
            PointI { x: 30, y: 30 },
            PointI { x: 9, y: 29 },
        ],
    }));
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
