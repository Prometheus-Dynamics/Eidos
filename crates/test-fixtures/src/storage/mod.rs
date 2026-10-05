use eidos_core::FrameLease;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::{FrameFormatClass, luma_source, validate_readable};
use eidos_geometry::{PointF, PointI, Quad, RectI};

use crate::{FixtureFormat, FixtureSize, FrameFixture};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameQualityMetrics {
    pub total_pixels: usize,
    pub differing_pixels: usize,
    pub max_abs_error: u8,
    pub mean_abs_error: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdDecisionMetrics {
    pub total_pixels: usize,
    pub disagreements: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BinaryRegionMetrics {
    pub total_pixels: usize,
    pub left_foreground: usize,
    pub right_foreground: usize,
    pub intersection: usize,
    pub union: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub iou: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CandidateSetStabilityMetrics {
    pub expected_count: usize,
    pub actual_count: usize,
    pub matched: usize,
    pub missed: usize,
    pub extra: usize,
    pub max_match_distance: f32,
    pub mean_match_distance: f32,
}

pub fn assert_same_first_plane_storage(left: &FrameLease, right: &FrameLease) {
    let left = left.planes().pop().expect("left plane");
    let right = right.planes().pop().expect("right plane");
    assert_eq!(left.data().as_ptr(), right.data().as_ptr());
}

pub fn frame_quality_metrics(left: &FrameLease, right: &FrameLease) -> FrameQualityMetrics {
    assert_eq!(left.descriptor().width, right.descriptor().width);
    assert_eq!(left.descriptor().height, right.descriptor().height);
    let left_plane = left.planes().pop().expect("left plane");
    let right_plane = right.planes().pop().expect("right plane");
    assert_eq!(left_plane.data().len(), right_plane.data().len());

    let mut metrics = FrameQualityMetrics {
        total_pixels: left_plane.data().len(),
        ..FrameQualityMetrics::default()
    };
    let mut total_abs_error = 0u64;
    for (&a, &b) in left_plane.data().iter().zip(right_plane.data()) {
        let error = a.abs_diff(b);
        if error != 0 {
            metrics.differing_pixels += 1;
            metrics.max_abs_error = metrics.max_abs_error.max(error);
            total_abs_error += u64::from(error);
        }
    }
    if metrics.total_pixels != 0 {
        metrics.mean_abs_error = total_abs_error as f32 / metrics.total_pixels as f32;
    }
    metrics
}

pub fn threshold_decision_metrics(
    left: &FrameLease,
    right: &FrameLease,
    threshold: u8,
) -> ThresholdDecisionMetrics {
    assert_eq!(left.descriptor().width, right.descriptor().width);
    assert_eq!(left.descriptor().height, right.descriptor().height);
    let left_plane = left.planes().pop().expect("left plane");
    let right_plane = right.planes().pop().expect("right plane");
    assert_eq!(left_plane.data().len(), right_plane.data().len());

    let mut metrics = ThresholdDecisionMetrics {
        total_pixels: left_plane.data().len(),
        disagreements: 0,
    };
    for (&a, &b) in left_plane.data().iter().zip(right_plane.data()) {
        metrics.disagreements += usize::from((a > threshold) != (b > threshold));
    }
    metrics
}

pub fn binary_region_metrics(
    left: &FrameLease,
    right: &FrameLease,
    foreground_threshold: u8,
) -> BinaryRegionMetrics {
    assert_eq!(left.descriptor().width, right.descriptor().width);
    assert_eq!(left.descriptor().height, right.descriptor().height);
    let width = left.descriptor().width as usize;
    let height = left.descriptor().height as usize;
    let left_rows = left.visible_rows(0).expect("left visible rows");
    let right_rows = right.visible_rows(0).expect("right visible rows");

    let mut metrics = BinaryRegionMetrics {
        total_pixels: width * height,
        ..BinaryRegionMetrics::default()
    };
    for y in 0..height {
        let left_row = left_rows.row(y).expect("left row");
        let right_row = right_rows.row(y).expect("right row");
        for (&left_value, &right_value) in left_row
            .data()
            .iter()
            .take(width)
            .zip(right_row.data().iter().take(width))
        {
            let left_fg = left_value > foreground_threshold;
            let right_fg = right_value > foreground_threshold;
            metrics.left_foreground += usize::from(left_fg);
            metrics.right_foreground += usize::from(right_fg);
            metrics.intersection += usize::from(left_fg && right_fg);
            metrics.union += usize::from(left_fg || right_fg);
            metrics.false_positive += usize::from(!left_fg && right_fg);
            metrics.false_negative += usize::from(left_fg && !right_fg);
        }
    }
    metrics.iou = if metrics.union == 0 {
        1.0
    } else {
        metrics.intersection as f32 / metrics.union as f32
    };
    metrics
}

pub fn point_candidate_stability_metrics(
    expected: &[PointF],
    actual: &[PointF],
    tolerance: f32,
) -> CandidateSetStabilityMetrics {
    candidate_stability_metrics(expected, actual, tolerance, |a, b| a.distance(*b))
}

pub fn quad_candidate_stability_metrics(
    expected: &[Quad],
    actual: &[Quad],
    tolerance: f32,
) -> CandidateSetStabilityMetrics {
    candidate_stability_metrics(expected, actual, tolerance, quad_max_corner_distance)
}

fn candidate_stability_metrics<T>(
    expected: &[T],
    actual: &[T],
    tolerance: f32,
    mut distance: impl FnMut(&T, &T) -> f32,
) -> CandidateSetStabilityMetrics {
    let mut matched_actual = vec![false; actual.len()];
    let mut metrics = CandidateSetStabilityMetrics {
        expected_count: expected.len(),
        actual_count: actual.len(),
        ..CandidateSetStabilityMetrics::default()
    };
    let mut total_match_distance = 0.0f32;

    for expected_candidate in expected {
        let mut best = None;
        for (index, actual_candidate) in actual.iter().enumerate() {
            if matched_actual[index] {
                continue;
            }
            let candidate_distance = distance(expected_candidate, actual_candidate);
            if candidate_distance <= tolerance
                && best.is_none_or(|(_, best_distance)| candidate_distance < best_distance)
            {
                best = Some((index, candidate_distance));
            }
        }
        if let Some((index, candidate_distance)) = best {
            matched_actual[index] = true;
            metrics.matched += 1;
            metrics.max_match_distance = metrics.max_match_distance.max(candidate_distance);
            total_match_distance += candidate_distance;
        }
    }

    metrics.missed = expected.len().saturating_sub(metrics.matched);
    metrics.extra = actual.len().saturating_sub(metrics.matched);
    if metrics.matched != 0 {
        metrics.mean_match_distance = total_match_distance / metrics.matched as f32;
    }
    metrics
}

fn quad_max_corner_distance(left: &Quad, right: &Quad) -> f32 {
    left.corners
        .iter()
        .zip(right.corners)
        .map(|(a, b)| a.distance(b))
        .fold(0.0f32, f32::max)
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
