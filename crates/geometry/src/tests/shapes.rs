use super::*;

#[test]
fn line_segment_reports_length_midpoint_and_vector() {
    let segment = LineSegment::new(PointF { x: 1.0, y: 2.0 }, PointF { x: 4.0, y: 6.0 });

    assert_eq!(segment.vector(), PointF { x: 3.0, y: 4.0 });
    assert_eq!(segment.length_squared(), 25.0);
    assert_eq!(segment.length(), 5.0);
    assert_eq!(segment.midpoint(), PointF { x: 2.5, y: 4.0 });
}

#[test]
fn quad_reports_area_center_bounds_and_edges() {
    let quad = Quad::new([
        PointF { x: 1.0, y: 1.0 },
        PointF { x: 5.0, y: 1.0 },
        PointF { x: 4.0, y: 4.0 },
        PointF { x: 0.0, y: 4.0 },
    ]);

    assert_eq!(quad.area(), 12.0);
    assert_eq!(quad.signed_area(), 12.0);
    assert_eq!(quad.center(), PointF { x: 2.5, y: 2.5 });
    assert_eq!(
        quad.bounds(),
        RectF {
            x: 0.0,
            y: 1.0,
            width: 5.0,
            height: 3.0,
        }
    );
    assert_eq!(
        quad.edge(3),
        LineSegment::new(PointF { x: 0.0, y: 4.0 }, PointF { x: 1.0, y: 1.0 })
    );
}

#[test]
fn quad_contains_accepts_inside_and_edge_points() {
    let quad = Quad::from_points_i([
        PointI { x: 0, y: 0 },
        PointI { x: 4, y: 0 },
        PointI { x: 4, y: 4 },
        PointI { x: 0, y: 4 },
    ]);

    assert!(quad.contains(PointF { x: 2.0, y: 2.0 }));
    assert!(quad.contains(PointF { x: 4.0, y: 2.0 }));
    assert!(!quad.contains(PointF { x: 5.0, y: 2.0 }));
}

#[test]
fn rotated_rect_builds_clockwise_corners_and_bounds() {
    let rect = RotatedRect::new(
        PointF { x: 10.0, y: 20.0 },
        SizeF {
            width: 4.0,
            height: 2.0,
        },
        90.0,
    );

    let corners = rect.corners();
    assert!((corners[0].x - 11.0).abs() < 0.0001);
    assert!((corners[0].y - 18.0).abs() < 0.0001);
    assert!((corners[2].x - 9.0).abs() < 0.0001);
    assert!((corners[2].y - 22.0).abs() < 0.0001);
    assert_eq!(rect.area(), 8.0);
    let bounds = rect.bounds();
    assert!((bounds.x - 9.0).abs() < 0.0001);
    assert!((bounds.y - 18.0).abs() < 0.0001);
    assert!((bounds.width - 2.0).abs() < 0.0001);
    assert!((bounds.height - 4.0).abs() < 0.0001);
}

#[test]
fn affine_transform_applies_composes_and_inverts() {
    let transform = AffineTransform::translation(10.0, 2.0).then(AffineTransform::scale(2.0, 3.0));
    let point = PointF { x: 1.0, y: 4.0 };
    let transformed = transform.apply(point);

    assert_eq!(transformed, PointF { x: 22.0, y: 18.0 });
    let restored = transform.inverse().expect("inverse").apply(transformed);
    assert!((restored.x - point.x).abs() < 0.0001);
    assert!((restored.y - point.y).abs() < 0.0001);
    assert!(AffineTransform::scale(0.0, 1.0).inverse().is_none());
}

#[test]
fn perspective_transform_applies_composes_and_inverts() {
    let perspective =
        PerspectiveTransform::new([[2.0, 0.0, 10.0], [0.0, 2.0, 20.0], [0.0, 0.5, 1.0]]);
    let point = PointF { x: 2.0, y: 2.0 };
    let transformed = perspective.apply(point).expect("mapped point");

    assert!((transformed.x - 7.0).abs() < 0.0001);
    assert!((transformed.y - 12.0).abs() < 0.0001);
    let restored = perspective
        .inverse()
        .expect("inverse")
        .apply(transformed)
        .expect("restored");
    assert!((restored.x - point.x).abs() < 0.0001);
    assert!((restored.y - point.y).abs() < 0.0001);

    let composed = AffineTransform::translation(1.0, 2.0)
        .to_perspective()
        .then(AffineTransform::scale(3.0, 4.0).to_perspective());
    assert_eq!(
        composed.apply(PointF { x: 1.0, y: 1.0 }).expect("composed"),
        PointF { x: 6.0, y: 12.0 }
    );
    assert!(
        PerspectiveTransform::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]])
            .inverse()
            .is_none()
    );
}
