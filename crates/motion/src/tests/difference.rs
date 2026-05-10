use super::*;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, CvPathPolicy, EidosError, FourCc,
    MotionMask, cv_path_declaration,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn frame_difference_identical_frames_produce_empty_mask() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("current");
    let mut dst = motion_mask(4, 2, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 0,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_marks_changed_region() {
    let prev = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[2..=3].fill(80);
            }
        });
    let mut dst = motion_mask(5, 3, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 10,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 255, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
}

#[test]
fn frame_difference_metrics_report_native_path_and_roi() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[2] = 80;
        });
    let mut dst = motion_mask(4, 2, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 20,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi(FrameDifferenceRoiArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
        roi: eidos_frame::FrameRoi {
            x: 2,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("roi difference");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.roi_dimensions.expect("roi").width, 2);
    assert_eq!(metrics.counters.input_pixels_read, 8);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
}

#[test]
fn absolute_roi_threshold_and_heatmap_trail_primitives_work() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[1] = 60;
                row.data()[2] = 80;
            }
            if y == 1 {
                row.data()[2] = 40;
            }
        });

    let mut diff = heatmap(4, 2, 1);
    AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .apply(AbsoluteDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut diff,
        })
        .expect("absolute difference");
    let plane = diff.as_frame().planes().pop().expect("diff plane");
    assert_eq!(&plane.data()[0..4], &[0, 50, 70, 0]);

    let mut roi_mask = motion_mask(4, 2, 0);
    FrameDifference::new(FrameDifferenceConfig {
        threshold: 20,
        ..FrameDifferenceConfig::default()
    })
    .apply_roi(FrameDifferenceRoiArgs {
        prev: &prev,
        current: &current,
        dst: &mut roi_mask,
        roi: eidos_frame::FrameRoi {
            x: 2,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("roi difference");
    let plane = roi_mask.as_frame().planes().pop().expect("roi plane");
    assert_eq!(&plane.data()[0..8], &[0, 0, 255, 0, 0, 0, 255, 0]);

    let mut hysteresis = motion_mask(4, 2, 0);
    let mut threshold = ThresholdDifference::new(ThresholdDifferenceConfig {
        low: 25,
        high: 60,
        ..ThresholdDifferenceConfig::default()
    });
    threshold
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut hysteresis,
        })
        .expect("hysteresis");
    let scratch_capacity = threshold.scratch_capacity_bytes();
    threshold
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut hysteresis,
        })
        .expect("hysteresis reuse");
    assert_eq!(threshold.scratch_capacity_bytes(), scratch_capacity);
    let plane = hysteresis
        .as_frame()
        .planes()
        .pop()
        .expect("hysteresis plane");
    assert_eq!(&plane.data()[0..8], &[0, 255, 255, 0, 0, 0, 255, 0]);

    let mut trail = heatmap(4, 2, 0);
    MotionTrail::new(MotionTrailConfig {
        active_increment: 10,
        inactive_decay: 1,
    })
    .apply(MotionTrailArgs {
        mask: &hysteresis,
        heatmap: &mut trail,
    })
    .expect("trail");
    HeatMapFade::new(HeatMapFadeConfig { decay: 4 })
        .apply(HeatMapFadeArgs {
            heatmap: &mut trail,
        })
        .expect("fade");
    let plane = trail.as_frame().planes().pop().expect("trail plane");
    assert_eq!(&plane.data()[0..8], &[0, 6, 6, 0, 0, 0, 6, 0]);
}

#[test]
fn frame_difference_metrics_report_derived_luma_policy_and_supported_paths() {
    let path = cv_path_declaration(FrameDifference::supported_paths(), FourCc::BGR3, FourCc::R8)
        .expect("BGR3 path");
    assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(path.io_shape.input_reads_per_pixel, 6);
    assert_eq!(path.io_shape.output_writes_per_pixel, 1);

    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    assert_eq!(op.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    op.set_path_policy(CvPathPolicy::RequireNative);
    let err = op
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");
    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn frame_difference_reads_packed_bgr_luma_without_gray_copy() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_handles_padded_non_native_luma_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(5)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(7)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(3, 2, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        mode: DifferenceMode::CurrentBrighter,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[255, 255, 255]);
    assert_eq!(&plane.data()[7..8], &[0xA5]);
}

#[test]
fn frame_difference_cleanup_removes_isolated_motion() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = motion_mask(3, 3, 0);

    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        cleanup: Some(MotionCleanupConfig { min_neighbors: 1 }),
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..9], &[0; 9]);
    assert_eq!(op.metrics().counters.materializations, 1);
    assert_eq!(op.metrics().counters.temporary_bytes_allocated, 9);
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::AllocatedTemporary)
    );
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::FallbackPath)
    );
}

#[test]
fn frame_difference_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let prev = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("prev");
        let current = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("current");
        let mut dst = motion_mask(2, 2, 0);

        FrameDifference::new(FrameDifferenceConfig {
            threshold: 100,
            ..FrameDifferenceConfig::default()
        })
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
        .expect("difference");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..4], &[255, 255, 255, 255]);
    }
}

#[test]
fn frame_difference_rejects_mismatched_sizes_and_compressed_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect_err("mismatched size should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));

    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);
    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &compressed,
        current: &current,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}

#[test]
fn frame_difference_rejects_wrong_destination_format() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect_err("destination format should fail");

    assert!(matches!(
        err,
        EidosError::InvalidRasterRole {
            fourcc: FourCc::BGR3,
            ..
        }
    ));
}
