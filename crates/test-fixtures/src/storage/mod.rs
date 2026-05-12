use eidos_core::FrameLease;
use eidos_frame::{FrameFormatClass, luma_source, validate_readable};
use eidos_geometry::{PointF, PointI, Quad, RectI};

use crate::{FixtureFormat, FixtureSize, FrameFixture};

pub fn assert_same_first_plane_storage(left: &FrameLease, right: &FrameLease) {
    let left = left.planes().pop().expect("left plane");
    let right = right.planes().pop().expect("right plane");
    assert_eq!(left.data().as_ptr(), right.data().as_ptr());
}

pub fn assert_frame_approx_eq(left: &FrameLease, right: &FrameLease, tolerance: u8) {
    assert_eq!(left.descriptor().width, right.descriptor().width);
    assert_eq!(left.descriptor().height, right.descriptor().height);
    let left_plane = left.planes().pop().expect("left plane");
    let right_plane = right.planes().pop().expect("right plane");
    assert_eq!(left_plane.data().len(), right_plane.data().len());
    for (index, (&a, &b)) in left_plane
        .data()
        .iter()
        .zip(right_plane.data().iter())
        .enumerate()
    {
        assert!(
            a.abs_diff(b) <= tolerance,
            "pixel byte {index} differs: {a} vs {b}, tolerance {tolerance}"
        );
    }
}

pub fn assert_mask_pixel(frame: &FrameLease, x: usize, y: usize, expected: u8) {
    let rows = frame.visible_rows(0).expect("mask rows");
    let row = rows.row(y).expect("mask row");
    assert_eq!(row.data()[x], expected);
}

pub fn assert_component_bounds(actual: RectI, expected: RectI) {
    assert_eq!(actual, expected);
}

pub fn assert_point_near(actual: PointF, expected: PointF, tolerance: f32) {
    assert!(
        actual.distance(expected) <= tolerance,
        "point {:?} is not within {tolerance} of {:?}",
        actual,
        expected
    );
}

pub fn assert_quad_near(actual: Quad, expected: Quad, tolerance: f32) {
    for (actual, expected) in actual.corners.into_iter().zip(expected.corners) {
        assert_point_near(actual, expected, tolerance);
    }
}

pub fn smoke_readable_format(format: FixtureFormat) -> FrameFormatClass {
    let frame = FrameFixture::new(FixtureSize {
        width: if matches!(format, FixtureFormat::Nv12) {
            4
        } else {
            3
        },
        height: if matches!(format, FixtureFormat::Nv12) {
            4
        } else {
            2
        },
    })
    .format(format)
    .build()
    .expect("fixture");
    validate_readable(&frame).expect("readable").format_class()
}

pub fn smoke_luma_source(format: FixtureFormat) -> usize {
    let frame = FrameFixture::new(FixtureSize {
        width: if matches!(format, FixtureFormat::Nv12) {
            4
        } else {
            3
        },
        height: if matches!(format, FixtureFormat::Nv12) {
            4
        } else {
            2
        },
    })
    .format(format)
    .build()
    .expect("fixture");
    luma_source(&frame, eidos_frame::LumaPolicy::PreferNative)
        .expect("luma")
        .rows()
        .expect("rows")
        .width()
}

pub fn assert_keypoint_set_contains(points: &[PointF], expected: PointF, tolerance: f32) {
    assert!(
        points
            .iter()
            .any(|point| point.distance(expected) <= tolerance),
        "expected keypoint {:?} within {tolerance}",
        expected
    );
}

pub fn assert_point_i(actual: PointI, expected: PointI) {
    assert_eq!(actual, expected);
}
