use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_test_fixtures::{FixtureSize, FrameFixture};

#[test]
fn rect_contains_uses_half_open_edges() {
    let rect = RectI {
        x: 10,
        y: 20,
        width: 3,
        height: 2,
    };

    assert!(rect.contains(PointI { x: 10, y: 20 }));
    assert!(rect.contains(PointI { x: 12, y: 21 }));
    assert!(!rect.contains(PointI { x: 13, y: 21 }));
    assert!(!rect.contains(PointI { x: 12, y: 22 }));
}

#[test]
fn rect_intersection_returns_half_open_overlap() {
    let a = RectI {
        x: 0,
        y: 0,
        width: 4,
        height: 4,
    };
    let b = RectI {
        x: 2,
        y: 1,
        width: 4,
        height: 2,
    };

    assert_eq!(
        a.intersection(b),
        RectI {
            x: 2,
            y: 1,
            width: 2,
            height: 2,
        }
    );
    assert!(a.intersects(b));
}

#[test]
fn rect_intersection_for_touching_edges_is_empty() {
    let a = RectI {
        x: 0,
        y: 0,
        width: 4,
        height: 4,
    };
    let b = RectI {
        x: 4,
        y: 1,
        width: 2,
        height: 2,
    };

    assert_eq!(
        a.intersection(b),
        RectI {
            x: 4,
            y: 1,
            width: 0,
            height: 0,
        }
    );
    assert!(!a.intersects(b));
}

#[test]
fn rect_clip_handles_negative_origin() {
    let rect = RectI {
        x: -2,
        y: 1,
        width: 5,
        height: 5,
    };
    let bounds = RectI {
        x: 0,
        y: 0,
        width: 4,
        height: 4,
    };

    assert_eq!(
        rect.clipped_to(bounds),
        RectI {
            x: 0,
            y: 1,
            width: 3,
            height: 3,
        }
    );
}

#[test]
fn roi_descriptor_builds_zero_copy_frame_view_with_origin() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("frame");
    let ptr = frame.planes().pop().expect("plane").data().as_ptr();

    let roi = RoiDescriptor::new(RectI {
        x: 1,
        y: 1,
        width: 2,
        height: 1,
    })
    .expect("roi");
    let view = roi.view(&frame).expect("view");

    assert_eq!(roi.origin, PointI { x: 1, y: 1 });
    assert_eq!(view.roi().x, 1);
    assert_eq!(
        view.frame().planes().pop().expect("plane").data().as_ptr(),
        ptr
    );
}
