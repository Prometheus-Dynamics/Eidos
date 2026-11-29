use super::*;
use eidos_aruco::{ArucoDetection2d, ArucoQuad, PointI};
use eidos_contour::ContourTraceAlgorithm;
use eidos_mask::AdaptiveThresholdConfig;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

#[test]
fn full_detector_runs_pipeline() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let frame = bordered_marker_frame(22, 0);

    let output = ArucoDetector::new(ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dict.max_correction_bits,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 1,
                offset: 0,
            },
            invert: true,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 6,
            min_height: 6,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    })
    .apply_with_report(&frame)
    .expect("detect");

    let detections = output.detections;
    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 22);
    assert_eq!(
        output
            .report
            .stage(DetectorStage::CandidateSource)
            .expect("candidate diagnostic")
            .output_count,
        1
    );
    assert_eq!(
        output
            .report
            .stage(DetectorStage::Decode)
            .expect("decode diagnostic")
            .output_count,
        1
    );
    assert_eq!(
        output
            .report
            .stage(DetectorStage::Output)
            .expect("output diagnostic")
            .output_count,
        1
    );
    assert_eq!(output.report.timings.len(), 3);
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::AdaptiveMeanThreshold)
            .expect("threshold breakdown")
            .output_count,
        1
    );
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::ContourTrace)
            .expect("contour breakdown")
            .output_count,
        1
    );
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::CandidateFilter)
            .expect("candidate filter breakdown")
            .output_count,
        1
    );
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::BitGridSampling)
            .expect("bit sampling breakdown")
            .input_count,
        1
    );
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::DictionaryDecode)
            .expect("dictionary decode breakdown")
            .output_count,
        1
    );
    assert!(
        output
            .report
            .timings
            .iter()
            .any(|timing| timing.stage == DetectorStage::Preprocess)
    );
}

#[test]
fn full_detector_can_reuse_detection_output() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let frame = bordered_marker_frame(22, 0);
    let config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dict.max_correction_bits,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 1,
                offset: 0,
            },
            invert: true,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 6,
            min_height: 6,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    };
    let mut detector = ArucoDetector::new(config);
    let mut detections = ArucoDetections {
        items: Vec::with_capacity(4),
    };
    let capacity = detections.items.capacity();

    let report = detector
        .apply_into_with_report(&frame, &mut detections)
        .expect("detect into");
    detector
        .apply_into(&frame, &mut detections)
        .expect("detect into again");

    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 22);
    assert_eq!(detections.items.capacity(), capacity);
    assert_eq!(
        report
            .substage(DetectorSubstage::DictionaryDecode)
            .expect("dictionary decode")
            .output_count,
        1
    );
}

#[test]
fn full_detector_accepts_candidate_roi() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let frame = bordered_marker_frame(22, 0);

    let output = ArucoDetector::new(ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dict.max_correction_bits,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 1,
                offset: 0,
            },
            invert: true,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 6,
            min_height: 6,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    })
    .apply_roi_with_report(ArucoDetectorRoiArgs {
        frame: (&frame).into(),
        roi: FrameRoi {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        },
    })
    .expect("detect");

    assert_eq!(output.detections.items.len(), 1);
    assert_eq!(output.detections.items[0].id, 22);
    assert_eq!(
        output
            .report
            .substage(DetectorSubstage::ContourTrace)
            .expect("contour breakdown")
            .output_count,
        1
    );
}

#[test]
fn full_detector_rejects_candidate_roi_outside_frame() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("frame");

    let mut detector = ArucoDetector::new(ArucoDetectorConfig::default());
    let err = detector
        .apply_roi_with_report(ArucoDetectorRoiArgs {
            frame: (&frame).into(),
            roi: FrameRoi {
                x: 3,
                y: 0,
                width: 2,
                height: 4,
            },
        })
        .expect_err("roi should be rejected");

    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn full_detector_reports_expected_rejected_candidate() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");

    let output = ArucoDetector::new(ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: 0,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 0,
                offset: 0,
            },
            invert: false,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    })
    .apply_with_report(&frame)
    .expect("detect");

    assert!(output.detections.items.is_empty());
    let decode = output
        .report
        .stage(DetectorStage::Decode)
        .expect("decode diagnostic");
    assert_eq!(decode.input_count, 1);
    assert_eq!(decode.output_count, 0);
    assert_eq!(decode.reject_count, 1);
    let dictionary = output
        .report
        .substage(DetectorSubstage::DictionaryDecode)
        .expect("dictionary breakdown");
    assert_eq!(dictionary.input_count, 1);
    assert_eq!(dictionary.output_count, 0);
    assert_eq!(dictionary.reject_count, 1);
}

#[test]
fn full_detector_clears_reused_detection_output_when_candidate_rejects() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    let mut detector = ArucoDetector::new(ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: 0,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 0,
                offset: 0,
            },
            invert: false,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    });
    let mut detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 99,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 3, y: 0 },
                    PointI { x: 3, y: 3 },
                    PointI { x: 0, y: 3 },
                ],
            },
        }],
    };
    let capacity = detections.items.capacity();

    let report = detector
        .apply_into_with_report(&frame, &mut detections)
        .expect("detect into reused output");

    assert!(detections.items.is_empty());
    assert_eq!(detections.items.capacity(), capacity);
    let output = report
        .stage(DetectorStage::Output)
        .expect("output diagnostic");
    assert_eq!(output.output_count, 0);
    let dictionary = report
        .substage(DetectorSubstage::DictionaryDecode)
        .expect("dictionary diagnostic");
    assert_eq!(dictionary.reject_count, 1);
}

#[test]
fn prepared_aruco_detector_plan_reuses_detector_for_same_shape_frames() {
    let config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 1,
                offset: 0,
            },
            invert: true,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 6,
            min_height: 6,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    };
    let plan = PreparedArucoDetectorPlan::new(config, 8, 8).expect("plan");
    let mut detector = plan.detector();
    let first = bordered_marker_frame(22, 0);
    let second = bordered_marker_frame(22, 0);

    let first_output = plan
        .apply_with_report(&mut detector, &first)
        .expect("first detect");
    let second_output = plan
        .apply_with_report(&mut detector, &second)
        .expect("second detect");

    assert_eq!(plan.marker_size(), 4);
    assert_eq!(first_output.detections.items[0].id, 22);
    assert_eq!(second_output.detections.items[0].id, 22);
}

#[test]
fn prepared_aruco_detector_plan_can_reuse_detection_output() {
    let config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::Aruco4x4_50,
        max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
        mask: ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 1,
                offset: 0,
            },
            invert: true,
        },
        quads: CandidateQuadFinderConfig {
            min_width: 6,
            min_height: 6,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            ..CandidateQuadFinderConfig::default()
        },
        decode: QuadDecodePolicy::POINT_128,
    };
    let plan = PreparedArucoDetectorPlan::new(config, 8, 8).expect("plan");
    let mut detector = plan.detector();
    let frame = bordered_marker_frame(22, 0);
    let mut detections = ArucoDetections {
        items: Vec::with_capacity(4),
    };
    let capacity = detections.items.capacity();

    let report = plan
        .apply_into_with_report(&mut detector, &frame, &mut detections)
        .expect("detect into");

    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 22);
    assert_eq!(detections.items.capacity(), capacity);
    assert_eq!(
        report
            .stage(DetectorStage::Output)
            .expect("output diagnostic")
            .output_count,
        1
    );
}

#[test]
fn prepared_aruco_detector_plan_rejects_shape_or_config_mismatch() {
    let config = ArucoDetectorConfig::default();
    let plan = PreparedArucoDetectorPlan::new(config, 4, 4).expect("plan");
    let wrong_shape = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build()
    .expect("wrong shape");
    let mut wrong_detector = ArucoDetector::new(ArucoDetectorConfig {
        max_correction_bits: 0,
        ..config
    });

    assert!(plan.ensure_compatible(&wrong_shape).is_err());
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("frame");
    assert!(plan.apply_with_report(&mut wrong_detector, &frame).is_err());
}

fn bordered_marker_frame(id: u32, rotation: u8) -> FrameLease {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = eidos_aruco::BitGrid::from_marker(dict, id, rotation).expect("marker grid");
    let mut frame = FrameFixture::new(FixtureSize {
        width: 8,
        height: 8,
    })
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 || y == 6 {
                row.data()[1..=6].fill(0);
                return;
            }
            if !(2..=5).contains(&y) {
                return;
            }
            row.data()[1] = 0;
            row.data()[6] = 0;
            for x in 0..4 {
                row.data()[x + 2] = if grid.bit(x, y - 2) { 255 } else { 0 };
            }
        });
    frame
}
