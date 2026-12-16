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

struct TestScopedExecutor(&'static [u32]);

impl eidos_core::BandExecutor for TestScopedExecutor {
    fn worker_count(&self) -> usize {
        self.0.iter().filter(|&&w| w > 0).count().max(1)
    }

    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, core::ops::Range<usize>) + Sync,
    {
        std::thread::scope(|s| {
            eidos_core::for_each_weighted_band(total_rows, self.0, |idx, range| {
                let f_ref = &f;
                s.spawn(move || f_ref(idx, range));
            });
        });
    }

    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
    {
        std::thread::scope(|s| {
            eidos_core::for_each_weighted_band_mut(
                total_rows,
                dst_stride,
                dst,
                self.0,
                |idx, range, slice| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range, slice));
                },
            );
        });
    }
}

fn multi_tag_scene(
    kind: ArucoDictionaryKind,
    width: usize,
    height: usize,
    tags: &[(u32, usize, usize, usize)],
) -> FrameLease {
    let dict = dictionary(kind);
    let total_cells = usize::from(dict.marker_size) + 2;
    let mut pixels = vec![235u8; width * height];
    for &(id, ox, oy, cell_px) in tags {
        let grid = eidos_aruco::BitGrid::from_marker(dict, id, 0).expect("marker grid");
        for cy in 0..total_cells {
            for cx in 0..total_cells {
                let border = cx == 0 || cy == 0 || cx + 1 == total_cells || cy + 1 == total_cells;
                let val = if !border && grid.bit(cx - 1, cy - 1) {
                    240u8
                } else {
                    16u8
                };
                for py in 0..cell_px {
                    let y = oy + cy * cell_px + py;
                    if y >= height {
                        continue;
                    }
                    let row = y * width;
                    for px in 0..cell_px {
                        let x = ox + cx * cell_px + px;
                        if x < width {
                            pixels[row + x] = val;
                        }
                    }
                }
            }
        }
    }
    eidos_frame::from_bytes(eidos_core::FourCc::R8, width as u32, height as u32, &pixels)
        .expect("scene frame")
}

#[test]
fn aruco_and_tracked_detectors_with_ncore_executor_match_serial_bit_for_bit() {
    let tags0 = [
        (3, 24, 20, 10),
        (11, 180, 24, 10),
        (27, 30, 130, 10),
        (42, 190, 128, 10),
    ];
    let tags1 = [
        (3, 26, 21, 10),
        (11, 182, 25, 10),
        (27, 32, 131, 10),
        (42, 192, 129, 10),
    ];
    let frame0 = multi_tag_scene(ArucoDictionaryKind::AprilTag36h11, 320, 240, &tags0);
    let frame1 = multi_tag_scene(ArucoDictionaryKind::AprilTag36h11, 320, 240, &tags1);

    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);

    // 1. ArucoDetector
    let det_cfg = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        max_correction_bits: dict.max_correction_bits,
        mask: ArucoMaskPrepConfig::default(),
        quads: CandidateQuadFinderConfig::default(),
        decode: QuadDecodePolicy::ADAPTIVE,
    };
    let mut serial_det = ArucoDetector::new(det_cfg);
    let want_aruco = serial_det.apply(&frame0).expect("serial aruco");
    assert_eq!(want_aruco.items.len(), 4);

    for weights in [&[1u32][..], &[1, 1], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
        let mut exec_det = ArucoDetector::new(det_cfg);
        let got = exec_det
            .apply_with_executor(&frame0, &TestScopedExecutor(weights))
            .expect("ncore aruco");
        assert_eq!(got, want_aruco, "ArucoDetector weights={weights:?}");
    }

    // 2. TrackedTagDetector (frame 0 full search + frame 1 tracked ROI)
    let make_tracked = || {
        TrackedTagDetector::new(
            TrackedTagStages {
                mask: ArucoMaskPrepConfig::default(),
                quads: CandidateQuadFinderConfig::default(),
                decoder: eidos_aruco::QuadDetectionDecoder::new_with_policy(
                    dict,
                    dict.max_correction_bits,
                    QuadDecodePolicy {
                        validation: None,
                        ..QuadDecodePolicy::ADAPTIVE
                    },
                ),
                validator: eidos_aruco::MarkerValidator::new(
                    dict,
                    eidos_aruco::MarkerValidationConfig::DEFAULT,
                ),
                refiner: eidos_aruco::CornerRefiner::default(),
                edge_offset: eidos_aruco::SUBPIXEL_QUAD_EDGE_OFFSET,
            },
            TrackedTagConfig::default(),
        )
    };

    let mut serial_tracked = make_tracked();
    let mut want0 = TrackedTagOutput::default();
    let mut want1 = TrackedTagOutput::default();
    serial_tracked
        .apply_frame_into(&frame0, &mut want0)
        .expect("serial tracked 0");
    let rep1 = serial_tracked
        .apply_frame_into(&frame1, &mut want1)
        .expect("serial tracked 1");
    assert_eq!(want0.validated.kept.items.len(), 4);
    assert_eq!(want1.validated.kept.items.len(), 4);
    assert!(rep1.tracked_pass && rep1.plan.full_search.is_none());

    for weights in [&[1u32][..], &[1, 1], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
        let exec = TestScopedExecutor(weights);
        let mut exec_tracked = make_tracked();
        let mut got0 = TrackedTagOutput::default();
        let mut got1 = TrackedTagOutput::default();
        exec_tracked
            .apply_frame_into_with_executor(&frame0, &mut got0, &exec)
            .expect("ncore tracked 0");
        exec_tracked
            .apply_frame_into_with_executor(&frame1, &mut got1, &exec)
            .expect("ncore tracked 1");
        assert_eq!(
            got0.validated.kept, want0.validated.kept,
            "Tracked frame0 kept weights={weights:?}"
        );
        assert_eq!(
            got0.refined, want0.refined,
            "Tracked frame0 refined weights={weights:?}"
        );
        assert_eq!(
            got1.validated.kept, want1.validated.kept,
            "Tracked frame1 kept weights={weights:?}"
        );
        assert_eq!(
            got1.refined, want1.refined,
            "Tracked frame1 refined weights={weights:?}"
        );
    }
}

#[test]
fn sparse_box2_change_cue_matches_downscaled_level_cue_bit_for_bit() {
    for (w, h) in [(64usize, 48usize), (131, 99), (320, 240)] {
        let p0: Vec<u8> = (0..w * h)
            .map(|i| ((i * 17 + (i / w) * 31) & 0xff) as u8)
            .collect();
        let p1: Vec<u8> = (0..w * h)
            .map(|i| ((i * 23 + (i / w) * 13 + 47) & 0xff) as u8)
            .collect();
        let f0 =
            eidos_frame::from_bytes(eidos_core::FourCc::R8, w as u32, h as u32, &p0).expect("f0");
        let f1 =
            eidos_frame::from_bytes(eidos_core::FourCc::R8, w as u32, h as u32, &p1).expect("f1");
        let l0 = eidos_frame::pyramid::box_downscale_luma(&f0, 1).expect("l0");
        let l1 = eidos_frame::pyramid::box_downscale_luma(&f1, 1).expect("l1");

        for step in [1usize, 4, 8, 13] {
            let mut cue_level = eidos_temporal::FrameChangeCue::new(step);
            let mut cue_direct = eidos_temporal::FrameChangeCue::new(step);

            let r0_level = cue_level
                .measure(
                    eidos_frame::luma_source(&l0, eidos_frame::LumaPolicy::PreferNative)
                        .expect("src")
                        .rows()
                        .expect("rows"),
                )
                .expect("m0");
            let r0_direct = cue_direct
                .measure_box2_luma(
                    eidos_frame::luma_source(&f0, eidos_frame::LumaPolicy::PreferNative)
                        .expect("src")
                        .rows()
                        .expect("rows"),
                )
                .expect("d0");
            assert_eq!(r0_direct, r0_level, "frame0 {w}x{h} step={step}");

            let r1_level = cue_level
                .measure(
                    eidos_frame::luma_source(&l1, eidos_frame::LumaPolicy::PreferNative)
                        .expect("src")
                        .rows()
                        .expect("rows"),
                )
                .expect("m1");
            let r1_direct = cue_direct
                .measure_box2_luma(
                    eidos_frame::luma_source(&f1, eidos_frame::LumaPolicy::PreferNative)
                        .expect("src")
                        .rows()
                        .expect("rows"),
                )
                .expect("d1");
            assert_eq!(r1_direct, r1_level, "frame1 {w}x{h} step={step}");
        }
    }
}

#[test]
fn tracked_new_fast_ncore_matches_serial_bit_for_bit() {
    let frame0 = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        640,
        480,
        &[(0, 60, 80, 12), (1, 440, 260, 12)],
    );
    let frame1 = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        640,
        480,
        &[(0, 66, 84, 12), (1, 434, 256, 12)],
    );

    let mut serial = TrackedTagDetector::new_fast(&eidos_aruco::dictionaries::DICT_APRILTAG_36H11);
    let mut want0 = TrackedTagOutput::default();
    let mut want1 = TrackedTagOutput::default();
    let r0 = serial.apply_frame_into(&frame0, &mut want0).expect("s0");
    let r1 = serial.apply_frame_into(&frame1, &mut want1).expect("s1");
    assert_eq!(want0.validated.kept.items.len(), 2);
    assert_eq!(want1.validated.kept.items.len(), 2);
    assert!(!r0.tracked_pass);
    assert!(r1.tracked_pass);
    assert_eq!(r1.fine_pixels, 0);
    assert_eq!(r1.coarse_pixels, 0);

    for weights in [&[1u32][..], &[1, 1], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
        let mut par = TrackedTagDetector::new_fast(&eidos_aruco::dictionaries::DICT_APRILTAG_36H11);
        let mut got0 = TrackedTagOutput::default();
        let mut got1 = TrackedTagOutput::default();
        par.apply_frame_into_with_executor(&frame0, &mut got0, &TestScopedExecutor(weights))
            .expect("p0");
        par.apply_frame_into_with_executor(&frame1, &mut got1, &TestScopedExecutor(weights))
            .expect("p1");
        assert_eq!(got0.validated.kept, want0.validated.kept, "f0 {weights:?}");
        assert_eq!(got0.refined, want0.refined, "f0 ref {weights:?}");
        assert_eq!(got1.validated.kept, want1.validated.kept, "f1 {weights:?}");
        assert_eq!(got1.refined, want1.refined, "f1 ref {weights:?}");
    }
}

#[test]
fn fast_track_tight_roi_keeps_full_recall_under_constant_velocity_and_abrupt_acceleration() {
    for (kind, dict, cell) in [
        (
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
        ),
        (
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
        ),
    ] {
        // 1. Steady 2x 96px tags: verify tight ROI (with direct_relock off)
        //    shrinks well below old 30,752 px, and with direct_relock on hits
        //    0 level_pixels.
        let mut cfg = TrackedTagConfig::FAST_TRACK;
        cfg.tracking.full_search_every = 1000;
        cfg.direct_relock = false;
        let mut det = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg);
        let mut out = TrackedTagOutput::default();
        let steady = multi_tag_scene(kind, 640, 480, &[(0, 80, 96, cell), (1, 464, 240, cell)]);
        let _ = det.apply_frame_into(&steady, &mut out).expect("f0");
        let rep = det.apply_frame_into(&steady, &mut out).expect("f1");
        assert!(rep.tracked_pass);
        assert_eq!(out.validated.kept.items.len(), 2);
        assert!(
            rep.level_pixels <= 14_000,
            "{kind:?} expected compact ROI <= 14,000 px, got {}",
            rep.level_pixels
        );

        // 2. Constant velocity (+4, +8, +16 px/frame), sudden start, sudden stop,
        //    and sudden reversal (+16 -> -16 px/frame): 100% recall on every
        //    tracked frame, both with ROI-only and direct_relock enabled.
        for direct_relock in [false, true] {
            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 1000;
            cfg.direct_relock = direct_relock;
            let mut det = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg);
            let deltas: &[isize] = &[
                0, 0, // steady
                4, 4, 4, // +4 px/frame
                8, 8, 8, // +8 px/frame
                16, 16, 16, // +16 px/frame
                0, 0, // abrupt stop from +16
                16, 16, // abrupt start from 0 -> +16
                -16, -16, // abrupt reversal +16 -> -16
            ];
            let mut x0 = 80isize;
            let mut y0 = 60isize;
            let mut x1 = 440isize;
            let mut y1 = 320isize;
            for (step, &dx) in deltas.iter().enumerate() {
                x0 += dx;
                y0 += dx / 4;
                x1 -= dx;
                y1 -= dx / 4;
                let frame = multi_tag_scene(
                    kind,
                    640,
                    480,
                    &[
                        (0, x0 as usize, y0 as usize, cell),
                        (1, x1 as usize, y1 as usize, cell),
                    ],
                );
                let rep = det.apply_frame_into(&frame, &mut out).expect("step");
                if step > 0 {
                    assert!(
                        rep.tracked_pass,
                        "{kind:?} relock={direct_relock} step={step} expected tracked"
                    );
                }
                assert_eq!(
                    out.validated.kept.items.len(),
                    2,
                    "{kind:?} relock={direct_relock} step={step} (dx={dx}) missed tag! rois={:?}",
                    det.last_rois()
                );
            }
        }
    }
}

fn patch_rect_luma(
    frame: &FrameLease,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    mut pixel_fn: impl FnMut(usize, usize) -> u8,
) -> FrameLease {
    let res = frame.format().resolution;
    let width = res.width.get() as usize;
    let height = res.height.get() as usize;
    let src = frame.luma_rows().expect("luma rows");
    let mut pixels = vec![0u8; width * height];
    for y in 0..height {
        let row = src.row(y).expect("row").data();
        pixels[y * width..(y + 1) * width].copy_from_slice(&row[..width]);
    }
    for dy in 0..h {
        let y = y0 + dy;
        if y >= height {
            continue;
        }
        for dx in 0..w {
            let x = x0 + dx;
            if x < width {
                pixels[y * width + x] = pixel_fn(dx, dy);
            }
        }
    }
    eidos_frame::from_bytes(eidos_core::FourCc::R8, width as u32, height as u32, &pixels)
        .expect("patched frame")
}

#[test]
fn direct_relock_zero_hallucination_under_occlusion_swap_and_new_entry() {
    for (kind, dict, cell) in [
        (
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            14usize,
        ),
        (
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
        ),
        (
            ArucoDictionaryKind::Aruco4x4_50,
            &eidos_aruco::dictionaries::DICT_4X4_50,
            14usize,
        ),
    ] {
        let side = (usize::from(dict.marker_size) + 2) * cell;
        let mut cfg = TrackedTagConfig::FAST_TRACK;
        cfg.tracking.full_search_every = 8;
        cfg.tracking.max_missed_frames = 3;
        let mut det = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg);
        assert!(det.direct_relock());
        let mut out = TrackedTagOutput::default();

        // 1. Acquire 2 tags, then verify static & smooth motion direct-relock
        //    with 0 level_pixels and sub-pixel corner accuracy <= 0.15 px.
        let f0 = multi_tag_scene(kind, 640, 480, &[(0, 80, 96, cell), (1, 420, 240, cell)]);
        let r0 = det.apply_frame_into(&f0, &mut out).expect("f0");
        assert!(r0.plan.full_search.is_some());
        assert_eq!(out.validated.kept.items.len(), 2);

        let f1 = multi_tag_scene(kind, 640, 480, &[(0, 84, 98, cell), (1, 416, 238, cell)]);
        let r1 = det.apply_frame_into(&f1, &mut out).expect("f1");
        assert!(r1.tracked_pass);
        assert_eq!(r1.direct_relock_hits, 2, "{kind:?} expected 2 relock hits");
        assert_eq!(r1.level_pixels, 0, "{kind:?} expected 0 level_pixels");
        assert_eq!(r1.rois, 0);
        assert_eq!(out.validated.kept.items.len(), 2);
        // Check corner accuracy against exact rendered edges of tag 0 at (84, 98).
        let idx0 = out
            .validated
            .kept
            .items
            .iter()
            .position(|d| d.id == 0)
            .expect("tag 0");
        let c0 = out.refined.items[idx0].corners;
        // Edge sits halfway between pixel 83 (bg) and 84 (border) => 83.5.
        let expected = [
            (83.5f32, 97.5f32),
            (83.5 + side as f32, 97.5),
            (83.5 + side as f32, 97.5 + side as f32),
            (83.5, 97.5 + side as f32),
        ];
        for (got, (ex, ey)) in c0.iter().zip(expected) {
            let err = ((got.x - ex).powi(2) + (got.y - ey).powi(2)).sqrt();
            assert!(
                err <= 0.15,
                "{kind:?} relock corner error {err:.3} px > 0.15 px (got={got:?}, exp=({ex},{ey}))"
            );
        }

        // 2. Sudden occlusion of tag 0 with 4 distinct distractors:
        //    (a) uniform bright bg, (b) solid black square at exact tag 0 rect,
        //    (c) mid-grey, (d) high-contrast checkerboard texture.
        //    Tag 0 MUST NEVER be hallucinated (0 false positives), while tag 1
        //    continues to direct-relock cleanly!
        let f_only1 = multi_tag_scene(kind, 640, 480, &[(1, 416, 238, cell)]);
        let distractors = [
            f_only1.clone(),
            patch_rect_luma(&f_only1, 84, 98, side, side, |_, _| 18u8),
            patch_rect_luma(&f_only1, 84, 98, side, side, |_, _| 128u8),
            patch_rect_luma(&f_only1, 84, 98, side, side, |dx, dy| {
                if ((dx / 4) ^ (dy / 4)) & 1 == 0 {
                    20u8
                } else {
                    235u8
                }
            }),
        ];
        for (case_i, occluded) in distractors.iter().enumerate() {
            det.reset();
            let _ = det.apply_frame_into(&f0, &mut out).expect("occ init");
            let _ = det.apply_frame_into(&f1, &mut out).expect("occ lock");
            let ro = det.apply_frame_into(occluded, &mut out).expect("occ frame");
            assert!(ro.tracked_pass, "{kind:?} case={case_i}");
            let ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
            assert_eq!(
                ids,
                vec![1],
                "{kind:?} distractor case={case_i} hallucinated occluded tag 0!"
            );
            assert_eq!(ro.direct_relock_hits, 1, "{kind:?} case={case_i}");
        }

        // Verify track 0 is cleanly dropped after max_missed_frames + 1 occluded frames.
        det.reset();
        let _ = det.apply_frame_into(&f0, &mut out).expect("drop init");
        let _ = det.apply_frame_into(&f1, &mut out).expect("drop lock");
        for _ in 0..5 {
            let _ = det.apply_frame_into(&f_only1, &mut out).expect("drop step");
            let ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
            assert_eq!(
                ids,
                vec![1],
                "{kind:?} occluded tag hallucinated during drop"
            );
        }
        assert_eq!(det.tracker().tracks().len(), 1);
        assert_eq!(det.tracker().tracks()[0].id, 1);

        // 3. In-place tag ID swap (tag 0 replaced by tag 5 at exact same position):
        //    Tag 0 MUST NOT be hallucinated; fallback detects tag 5 on the SAME frame.
        det.reset();
        let _ = det.apply_frame_into(&f0, &mut out).expect("swap init");
        let f_swap = multi_tag_scene(kind, 640, 480, &[(5, 80, 96, cell), (1, 420, 240, cell)]);
        let rs = det.apply_frame_into(&f_swap, &mut out).expect("swap frame");
        assert!(rs.tracked_pass);
        assert_eq!(
            rs.direct_relock_hits, 1,
            "{kind:?} only tag 1 should relock"
        );
        let mut ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            vec![1, 5],
            "{kind:?} expected swap fallback to report [1, 5] with zero tag-0 hallucination"
        );

        // 4. Newly entering tag 2 mid-stream: acquired on next periodic full search,
        //    then all 3 tags direct-relock with 0 level_pixels.
        det.reset();
        let _ = det.apply_frame_into(&f0, &mut out).expect("entry init");
        let f_three = multi_tag_scene(
            kind,
            640,
            480,
            &[(0, 80, 96, cell), (1, 420, 240, cell), (2, 250, 140, cell)],
        );
        let mut acquired = false;
        for _ in 0..8 {
            let r = det
                .apply_frame_into(&f_three, &mut out)
                .expect("entry step");
            if out.validated.kept.items.len() == 3 {
                acquired = true;
                assert!(r.plan.full_search.is_some());
                break;
            }
        }
        assert!(
            acquired,
            "{kind:?} newly entering tag 2 not acquired within schedule"
        );
        let r_after = det
            .apply_frame_into(&f_three, &mut out)
            .expect("entry relock");
        assert!(r_after.tracked_pass);
        assert_eq!(r_after.direct_relock_hits, 3);
        assert_eq!(r_after.level_pixels, 0);
        let mut ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![0, 1, 2]);
    }
}

#[test]
fn five_tag_direct_relock_and_roi_ncore_match_serial_bit_for_bit() {
    let tags0 = [
        (0, 48, 48, 12),
        (1, 240, 48, 12),
        (2, 440, 48, 12),
        (3, 120, 280, 12),
        (4, 380, 280, 12),
    ];
    let tags1 = [
        (0, 50, 49, 12),
        (1, 242, 47, 12),
        (2, 438, 49, 12),
        (3, 121, 278, 12),
        (4, 379, 282, 12),
    ];
    // Partial occlusion frame: tag 2 removed while 4 tags move smoothly.
    let tags2_partial = [
        (0, 52, 50, 12),
        (1, 244, 46, 12),
        (3, 122, 276, 12),
        (4, 378, 284, 12),
    ];
    let f0 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 640, 480, &tags0);
    let f1 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 640, 480, &tags1);
    let f2 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 640, 480, &tags2_partial);

    for direct_relock in [false, true] {
        let make = || {
            TrackedTagDetector::new_fast(&eidos_aruco::dictionaries::DICT_APRILTAG_16H5)
                .with_direct_relock(direct_relock)
        };
        let mut serial = make();
        let (mut w0, mut w1, mut w2) = (
            TrackedTagOutput::default(),
            TrackedTagOutput::default(),
            TrackedTagOutput::default(),
        );
        let sr0 = serial.apply_frame_into(&f0, &mut w0).expect("s0");
        let sr1 = serial.apply_frame_into(&f1, &mut w1).expect("s1");
        let sr2 = serial.apply_frame_into(&f2, &mut w2).expect("s2");
        assert!(sr0.plan.full_search.is_some());
        assert_eq!(w0.validated.kept.items.len(), 5);
        assert!(sr1.tracked_pass);
        assert_eq!(w1.validated.kept.items.len(), 5);
        assert!(sr2.tracked_pass);
        assert_eq!(w2.validated.kept.items.len(), 4);
        if direct_relock {
            assert_eq!(sr1.direct_relock_hits, 5);
            assert_eq!(sr1.level_pixels, 0);
            assert_eq!(sr2.direct_relock_hits, 4);
            assert!(sr2.level_pixels > 0);
        } else {
            assert_eq!(sr1.direct_relock_hits, 0);
            assert!(sr1.level_pixels > 0);
        }

        for weights in [&[1u32][..], &[1, 1], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
            let mut par = make();
            let (mut g0, mut g1, mut g2) = (
                TrackedTagOutput::default(),
                TrackedTagOutput::default(),
                TrackedTagOutput::default(),
            );
            let exec = TestScopedExecutor(weights);
            let pr0 = par
                .apply_frame_into_with_executor(&f0, &mut g0, &exec)
                .expect("p0");
            let pr1 = par
                .apply_frame_into_with_executor(&f1, &mut g1, &exec)
                .expect("p1");
            let pr2 = par
                .apply_frame_into_with_executor(&f2, &mut g2, &exec)
                .expect("p2");
            assert_eq!(
                g0.validated.kept, w0.validated.kept,
                "f0 {direct_relock} {weights:?}"
            );
            assert_eq!(g0.refined, w0.refined, "f0 ref {direct_relock} {weights:?}");
            assert_eq!(
                g1.validated.kept, w1.validated.kept,
                "f1 {direct_relock} {weights:?}"
            );
            assert_eq!(g1.refined, w1.refined, "f1 ref {direct_relock} {weights:?}");
            assert_eq!(pr1.direct_relock_hits, sr1.direct_relock_hits);
            assert_eq!(pr1.level_pixels, sr1.level_pixels);
            assert_eq!(
                g2.validated.kept, w2.validated.kept,
                "f2 {direct_relock} {weights:?}"
            );
            assert_eq!(g2.refined, w2.refined, "f2 ref {direct_relock} {weights:?}");
            assert_eq!(pr2.direct_relock_hits, sr2.direct_relock_hits);
            assert_eq!(pr2.level_pixels, sr2.level_pixels);
            assert_eq!(pr0.level_pixels, sr0.level_pixels);
        }
    }
}

#[test]
fn fast_coarse_acquires_and_tracks_on_quarter_res_level_and_matches_parallel() {
    let f0 = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        720,
        &[(0, 160, 140, 12), (1, 920, 420, 12)],
    );
    let f1 = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        720,
        &[(0, 168, 144, 12), (1, 912, 416, 12)],
    );
    let mut det =
        TrackedTagDetector::new_fast_coarse(&eidos_aruco::dictionaries::DICT_APRILTAG_36H11);
    assert_eq!(det.level_shift(), 2);
    let mut want0 = TrackedTagOutput::default();
    let mut want1 = TrackedTagOutput::default();
    let r0 = det.apply_frame_into(&f0, &mut want0).expect("f0");
    let r1 = det.apply_frame_into(&f1, &mut want1).expect("f1");
    assert!(r0.plan.full_search.is_some());
    assert_eq!(r0.level_pixels, (1280 / 4) * (720 / 4));
    assert_eq!(want0.validated.kept.items.len(), 2);
    assert!(r1.tracked_pass);
    assert!(
        r1.level_pixels <= 4_500,
        "expected compact 4x tracked ROI <= 4,500 px, got {}",
        r1.level_pixels
    );
    assert_eq!(want1.validated.kept.items.len(), 2);

    for weights in [&[1u32, 1][..], &[5, 3, 1]] {
        let mut par =
            TrackedTagDetector::new_fast_coarse(&eidos_aruco::dictionaries::DICT_APRILTAG_36H11);
        let mut got0 = TrackedTagOutput::default();
        let mut got1 = TrackedTagOutput::default();
        par.apply_frame_into_with_executor(&f0, &mut got0, &TestScopedExecutor(weights))
            .expect("p0");
        par.apply_frame_into_with_executor(&f1, &mut got1, &TestScopedExecutor(weights))
            .expect("p1");
        assert_eq!(got0.validated.kept, want0.validated.kept, "f0 {weights:?}");
        assert_eq!(got0.refined, want0.refined, "f0 ref {weights:?}");
        assert_eq!(got1.validated.kept, want1.validated.kept, "f1 {weights:?}");
        assert_eq!(got1.refined, want1.refined, "f1 ref {weights:?}");
    }
}

#[test]
fn direct_relock_velocity_extrapolation_fast_pan_stop_reversal_and_clamp() {
    let assert_tag_corners = |out: &TrackedTagOutput,
                              id: u32,
                              x: usize,
                              y: usize,
                              side: usize,
                              label: &str| {
        let idx = out
            .validated
            .kept
            .items
            .iter()
            .position(|d| d.id == id)
            .unwrap_or_else(|| panic!("{label}: missing tag {id}"));
        let c = out.refined.items[idx].corners;
        let expected = [
            (x as f32 - 0.5, y as f32 - 0.5),
            (x as f32 - 0.5 + side as f32, y as f32 - 0.5),
            (x as f32 - 0.5 + side as f32, y as f32 - 0.5 + side as f32),
            (x as f32 - 0.5, y as f32 - 0.5 + side as f32),
        ];
        for (got, (ex, ey)) in c.iter().zip(expected) {
            let err = ((got.x - ex).powi(2) + (got.y - ey).powi(2)).sqrt();
            assert!(
                err <= 0.15,
                "{label}: tag {id} corner error {err:.3} px > 0.15 px (got={got:?}, exp=({ex},{ey}))"
            );
        }
    };

    for (kind, dict, cell, w, h, shift, steps) in [
        (
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
            &[24usize, 32][..],
        ),
        (
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
            &[24usize, 32, 40][..],
        ),
    ] {
        let side = (usize::from(dict.marker_size) + 2) * cell;
        for &step in steps {
            let x0 = 120usize;
            let y0 = 110usize;
            let x1 = w - 280;
            let y1 = h - 220;
            let f0 = multi_tag_scene(kind, w, h, &[(0, x0, y0, cell), (1, x1, y1, cell)]);
            let f1 = multi_tag_scene(
                kind,
                w,
                h,
                &[(0, x0 + step, y0, cell), (1, x1 - step, y1, cell)],
            );
            let f2 = multi_tag_scene(
                kind,
                w,
                h,
                &[(0, x0 + 2 * step, y0, cell), (1, x1 - 2 * step, y1, cell)],
            );
            let f3 = multi_tag_scene(
                kind,
                w,
                h,
                &[(0, x0 + 3 * step, y0, cell), (1, x1 - 3 * step, y1, cell)],
            );
            // Sudden reversal from f3 (`+step -> -step`): back to f2 positions.
            let f4_rev = f2.clone();
            // Continued reversed pan (`-step` again): back to f1 positions.
            let f5_rev = f1.clone();

            // 1. Extrapolation ON (FAST_TRACK default): fast pan stays on direct_relock
            //    with 0 level_pixels and <= 0.15 px accuracy, AND sudden stop stays on
            //    direct_relock with 0 level_pixels and <= 0.15 px accuracy!
            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 16;
            let mut det =
                TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift);
            assert!(det.relock_velocity_extrapolation());
            assert_eq!(det.relock_max_velocity(), 48.0);
            let mut out = TrackedTagOutput::default();

            let r0 = det.apply_frame_into(&f0, &mut out).expect("f0");
            assert!(r0.plan.full_search.is_some());
            assert_eq!(out.validated.kept.items.len(), 2);

            let r1 = det.apply_frame_into(&f1, &mut out).expect("f1");
            assert!(r1.tracked_pass);
            assert_eq!(out.validated.kept.items.len(), 2);
            assert_tag_corners(&out, 0, x0 + step, y0, side, "f1");
            assert_tag_corners(&out, 1, x1 - step, y1, side, "f1");

            let r2 = det.apply_frame_into(&f2, &mut out).expect("f2");
            assert!(r2.tracked_pass);
            assert_eq!(
                r2.direct_relock_hits, 2,
                "{kind:?} step={step} f2 should direct-relock both tags"
            );
            assert_eq!(r2.level_pixels, 0, "{kind:?} step={step} f2 level_pixels");
            assert_eq!(r2.rois, 0);
            assert_tag_corners(&out, 0, x0 + 2 * step, y0, side, "f2");
            assert_tag_corners(&out, 1, x1 - 2 * step, y1, side, "f2");

            let r3 = det.apply_frame_into(&f3, &mut out).expect("f3");
            assert!(r3.tracked_pass);
            assert_eq!(r3.direct_relock_hits, 2, "{kind:?} step={step} f3");
            assert_eq!(r3.level_pixels, 0);
            assert_tag_corners(&out, 0, x0 + 3 * step, y0, side, "f3");
            assert_tag_corners(&out, 1, x1 - 3 * step, y1, side, "f3");

            // Sudden stop: hold f3 positions while velocity is +/- step.
            let r_stop = det.apply_frame_into(&f3, &mut out).expect("f_stop");
            assert!(r_stop.tracked_pass);
            assert_eq!(
                r_stop.direct_relock_hits, 2,
                "{kind:?} step={step} sudden stop should direct-relock via zero-velocity retry"
            );
            assert_eq!(
                r_stop.level_pixels, 0,
                "{kind:?} step={step} sudden stop px"
            );
            assert_eq!(out.validated.kept.items.len(), 2);
            assert_tag_corners(&out, 0, x0 + 3 * step, y0, side, "stop");
            assert_tag_corners(&out, 1, x1 - 3 * step, y1, side, "stop");

            // 2. Sudden reversal (`+step -> -step`): 0 hallucinations, 100% same-frame
            //    recovery with <= 0.15 px accuracy, then immediate re-lock on next -step!
            det.reset();
            let _ = det.apply_frame_into(&f0, &mut out).expect("rev f0");
            let _ = det.apply_frame_into(&f1, &mut out).expect("rev f1");
            let _ = det.apply_frame_into(&f2, &mut out).expect("rev f2");
            let _ = det.apply_frame_into(&f3, &mut out).expect("rev f3");
            let r_rev = det.apply_frame_into(&f4_rev, &mut out).expect("rev f4");
            assert!(r_rev.tracked_pass);
            assert_eq!(
                r_rev.direct_relock_hits, 0,
                "{kind:?} step={step} reversal must not hallucinate"
            );
            assert_eq!(out.validated.kept.items.len(), 2);
            assert_tag_corners(&out, 0, x0 + 2 * step, y0, side, "rev");
            assert_tag_corners(&out, 1, x1 - 2 * step, y1, side, "rev");

            let r_rev_next = det.apply_frame_into(&f5_rev, &mut out).expect("rev f5");
            assert!(r_rev_next.tracked_pass);
            assert_eq!(
                r_rev_next.direct_relock_hits, 2,
                "{kind:?} step={step} post-reversal steady pan should direct-relock"
            );
            assert_eq!(r_rev_next.level_pixels, 0);
            assert_tag_corners(&out, 0, x0 + step, y0, side, "rev_next");
            assert_tag_corners(&out, 1, x1 - step, y1, side, "rev_next");

            // 3. Occlusion during fast pan: tag 0 vanishes while moving at +step,
            //    with distractors at BOTH `c_t` (f2) and extrapolated `c_next` (f3).
            //    Must report ONLY tag 1 (0 hallucinations!).
            let f_occ_base = multi_tag_scene(kind, w, h, &[(1, x1 - 3 * step, y1, cell)]);
            let f_occ_dark = patch_rect_luma(&f_occ_base, x0 + 3 * step, y0, side, side, |_, _| 20);
            let f_occ_check = patch_rect_luma(
                &patch_rect_luma(&f_occ_base, x0 + 2 * step, y0, side, side, |dx, dy| {
                    if ((dx / 4) ^ (dy / 4)) & 1 == 0 {
                        22
                    } else {
                        232
                    }
                }),
                x0 + 3 * step,
                y0,
                side,
                side,
                |dx, dy| {
                    if ((dx / 4) ^ (dy / 4)) & 1 == 0 {
                        22
                    } else {
                        232
                    }
                },
            );
            for (occ_i, occ_frame) in [&f_occ_base, &f_occ_dark, &f_occ_check].iter().enumerate() {
                det.reset();
                let _ = det.apply_frame_into(&f0, &mut out).expect("occ f0");
                let _ = det.apply_frame_into(&f1, &mut out).expect("occ f1");
                let _ = det.apply_frame_into(&f2, &mut out).expect("occ f2");
                let r_occ = det.apply_frame_into(occ_frame, &mut out).expect("occ f3");
                assert!(r_occ.tracked_pass);
                assert_eq!(
                    r_occ.direct_relock_hits, 1,
                    "{kind:?} step={step} occ={occ_i}"
                );
                let ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
                assert_eq!(
                    ids,
                    vec![1],
                    "{kind:?} step={step} occ={occ_i} hallucinated tag 0!"
                );
            }

            // 4. Opt-in toggle OFF: `with_relock_velocity_extrapolation(false)` seeds at
            //    `c_t`, so fast pan (`>= 24 px/frame > max_jump=18`) falls back to ROI.
            let mut det_off = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg)
                .with_level_shift(shift)
                .with_relock_velocity_extrapolation(false);
            assert!(!det_off.relock_velocity_extrapolation());
            let _ = det_off.apply_frame_into(&f0, &mut out).expect("off f0");
            let _ = det_off.apply_frame_into(&f1, &mut out).expect("off f1");
            let r2_off = det_off.apply_frame_into(&f2, &mut out).expect("off f2");
            assert!(r2_off.tracked_pass);
            assert_eq!(r2_off.direct_relock_hits, 0);
            assert!(r2_off.level_pixels > 0);
            assert_eq!(out.validated.kept.items.len(), 2);
            assert_tag_corners(&out, 0, x0 + 2 * step, y0, side, "off f2");

            // 5. Velocity clamping: capping `relock_max_velocity` to 10 px on a >= 32 px
            //    pan leaves >= 22 px error (> max_jump 18), proving the clamp bounds
            //    extrapolation cleanly while ROI fallback still recovers both tags.
            if step >= 32 {
                let mut det_clamp = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg)
                    .with_level_shift(shift)
                    .with_relock_max_velocity(10.0);
                assert_eq!(det_clamp.relock_max_velocity(), 10.0);
                let _ = det_clamp.apply_frame_into(&f0, &mut out).expect("cl f0");
                let _ = det_clamp.apply_frame_into(&f1, &mut out).expect("cl f1");
                let r2_cl = det_clamp.apply_frame_into(&f2, &mut out).expect("cl f2");
                assert!(r2_cl.tracked_pass);
                assert_eq!(r2_cl.direct_relock_hits, 0);
                assert!(r2_cl.level_pixels > 0);
                assert_eq!(out.validated.kept.items.len(), 2);
                assert_tag_corners(&out, 0, x0 + 2 * step, y0, side, "clamp f2");
            }
        }
    }

    // 6. Multi-core bit-for-bit determinism across fast pan + sudden stop + reversal.
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let cell = 14usize;
    let seq = [
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 80, 90, cell), (1, 440, 260, cell)],
        ),
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 108, 90, cell), (1, 412, 260, cell)],
        ),
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 136, 90, cell), (1, 384, 260, cell)],
        ),
        // Sudden stop
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 136, 90, cell), (1, 384, 260, cell)],
        ),
        // Move again then sudden reversal
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 164, 90, cell), (1, 356, 260, cell)],
        ),
        multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            640,
            480,
            &[(0, 136, 90, cell), (1, 384, 260, cell)],
        ),
    ];
    let mut cfg = TrackedTagConfig::FAST_TRACK;
    cfg.tracking.full_search_every = 16;
    let mut serial = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg);
    let mut serial_outs = Vec::new();
    let mut serial_reps = Vec::new();
    for f in &seq {
        let mut o = TrackedTagOutput::default();
        let r = serial.apply_frame_into(f, &mut o).expect("serial");
        serial_outs.push(o);
        serial_reps.push(r);
    }
    assert_eq!(serial_reps[2].direct_relock_hits, 2);
    assert_eq!(serial_reps[2].level_pixels, 0);
    assert_eq!(serial_reps[3].direct_relock_hits, 2);
    assert_eq!(serial_reps[3].level_pixels, 0);

    for weights in [&[1u32][..], &[1, 1], &[5, 3, 1]] {
        let mut par = TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg);
        let exec = TestScopedExecutor(weights);
        for (i, f) in seq.iter().enumerate() {
            let mut o = TrackedTagOutput::default();
            let r = par
                .apply_frame_into_with_executor(f, &mut o, &exec)
                .expect("par");
            assert_eq!(
                o.validated.kept, serial_outs[i].validated.kept,
                "frame {i} {weights:?}"
            );
            assert_eq!(
                o.refined, serial_outs[i].refined,
                "frame {i} ref {weights:?}"
            );
            assert_eq!(
                r.direct_relock_hits, serial_reps[i].direct_relock_hits,
                "frame {i} hits {weights:?}"
            );
            assert_eq!(
                r.level_pixels, serial_reps[i].level_pixels,
                "frame {i} px {weights:?}"
            );
        }
    }
}

/// Renders a raw 8-bit Bayer mosaic (`FourCc::RGGB`/`BGGR`/`GRBG`/`GBRG`/`BA81`)
/// directly with realistic unbalanced CMOS sensor channel gains (`R=0.78`,
/// `G=1.00`, `B=0.68`) and optional textured background clutter — no R8 buffer.
fn multi_tag_bayer8_scene(
    fourcc: FourCc,
    kind: ArucoDictionaryKind,
    width: usize,
    height: usize,
    tags: &[(u32, usize, usize, usize)],
    textured: bool,
) -> FrameLease {
    let pattern = eidos_frame::BayerPattern::from_fourcc(fourcc).expect("bayer8");
    let dict = eidos_aruco::dictionary(kind);
    let cells = usize::from(dict.marker_size) + 2;
    let mut pixels = vec![0u8; width * height];
    let gain = |x: usize, y: usize| -> u32 {
        match pattern.sample_color(x, y) {
            eidos_frame::BayerSampleColor::Red => 78,
            eidos_frame::BayerSampleColor::Green => 100,
            eidos_frame::BayerSampleColor::Blue => 68,
        }
    };
    for y in 0..height {
        let row = &mut pixels[y * width..(y + 1) * width];
        for (x, px) in row.iter_mut().enumerate() {
            let base: u32 = if textured {
                let hash =
                    ((x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663)) >> 24;
                let tile = ((x / 16) ^ (y / 16)) & 1;
                if tile == 0 {
                    155 + (hash & 63)
                } else {
                    115 + (hash & 63)
                }
            } else {
                232
            };
            *px = ((base * gain(x, y) + 50) / 100).min(255) as u8;
        }
    }
    for &(id, ox, oy, cell) in tags {
        let grid = eidos_aruco::BitGrid::from_marker(dict, id, 0).expect("marker grid");
        let side = cells * cell;
        let qz = cell;
        for y in oy.saturating_sub(qz)..(oy + side + qz).min(height) {
            for x in ox.saturating_sub(qz)..(ox + side + qz).min(width) {
                pixels[y * width + x] = ((236 * gain(x, y) + 50) / 100).min(255) as u8;
            }
        }
        for cy in 0..cells {
            for cx in 0..cells {
                let is_border = cx == 0 || cy == 0 || cx + 1 == cells || cy + 1 == cells;
                let base: u32 = if !is_border && grid.bit(cx - 1, cy - 1) {
                    236
                } else {
                    24
                };
                for dy in 0..cell {
                    let y = oy + cy * cell + dy;
                    if y >= height {
                        continue;
                    }
                    for dx in 0..cell {
                        let x = ox + cx * cell + dx;
                        if x < width {
                            pixels[y * width + x] = ((base * gain(x, y) + 50) / 100).min(255) as u8;
                        }
                    }
                }
            }
        }
    }
    eidos_frame::from_bytes(fourcc, width as u32, height as u32, &pixels).expect("bayer8 frame")
}

#[test]
fn bayer8_zero_copy_full_and_direct_relock_all_four_patterns_subpixel_accurate() {
    let assert_bayer_corners = |out: &TrackedTagOutput,
                                id: u32,
                                x: usize,
                                y: usize,
                                side: usize,
                                label: &str| {
        let idx = out
            .validated
            .kept
            .items
            .iter()
            .position(|d| d.id == id)
            .unwrap_or_else(|| panic!("{label}: missing tag {id}"));
        let c = out.refined.items[idx].corners;
        let expected = [
            (x as f32 - 0.5, y as f32 - 0.5),
            (x as f32 - 0.5 + side as f32, y as f32 - 0.5),
            (x as f32 - 0.5 + side as f32, y as f32 - 0.5 + side as f32),
            (x as f32 - 0.5, y as f32 - 0.5 + side as f32),
        ];
        for (got, (ex, ey)) in c.iter().zip(expected) {
            let err = ((got.x - ex).powi(2) + (got.y - ey).powi(2)).sqrt();
            assert!(
                err <= 0.15,
                "{label}: tag {id} corner error {err:.3} px > 0.15 px (got={got:?}, exp=({ex},{ey}))"
            );
        }
    };

    // Verify ALL 4 Bayer CFA orders (+ BA81 alias) across 480p s=1 (16h5) and 720p s=2 (36h11).
    for (fourcc, kind, dict, cell, w, h, shift) in [
        (
            FourCc::RGGB,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
        (
            FourCc::GRBG,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::GBRG,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
        (
            FourCc::BA81,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
    ] {
        let side = (usize::from(dict.marker_size) + 2) * cell;
        let step = 28usize;
        let (x0, y0, x1, y1) = (100usize, 100usize, w - 260, h - 220);
        let f0 = multi_tag_bayer8_scene(
            fourcc,
            kind,
            w,
            h,
            &[(0, x0, y0, cell), (1, x1, y1, cell)],
            false,
        );
        let f1 = multi_tag_bayer8_scene(
            fourcc,
            kind,
            w,
            h,
            &[(0, x0 + step, y0, cell), (1, x1 - step, y1, cell)],
            false,
        );
        let f2 = multi_tag_bayer8_scene(
            fourcc,
            kind,
            w,
            h,
            &[(0, x0 + 2 * step, y0, cell), (1, x1 - 2 * step, y1, cell)],
            false,
        );
        let f_occ =
            multi_tag_bayer8_scene(fourcc, kind, w, h, &[(1, x1 - 2 * step, y1, cell)], false);

        let mut cfg = TrackedTagConfig::FAST_TRACK;
        cfg.tracking.full_search_every = 16;
        let mut det =
            TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift);
        let mut out = TrackedTagOutput::default();

        // 1. FULL acquisition directly from raw Bayer8
        let r0 = det.apply_frame_into(&f0, &mut out).expect("bayer f0");
        assert!(r0.plan.full_search.is_some());
        assert_eq!(out.validated.kept.items.len(), 2, "{fourcc:?} f0");
        assert_bayer_corners(&out, 0, x0, y0, side, "bayer f0");
        assert_bayer_corners(&out, 1, x1, y1, side, "bayer f0");

        // 2. First pan step establishes velocity via same-frame ROI fallback
        let r1 = det.apply_frame_into(&f1, &mut out).expect("bayer f1");
        assert!(r1.tracked_pass);
        assert_eq!(out.validated.kept.items.len(), 2, "{fourcc:?} f1");
        assert_bayer_corners(&out, 0, x0 + step, y0, side, "bayer f1");

        // 3. Sustained +28 px/frame pan stays on direct_relock with 0 level_pixels
        //    AND skips the whole-frame change-cue scan (`r2.change.is_none()`).
        let r2 = det.apply_frame_into(&f2, &mut out).expect("bayer f2");
        assert!(r2.tracked_pass);
        assert_eq!(r2.direct_relock_hits, 2, "{fourcc:?} f2 relock");
        assert_eq!(r2.level_pixels, 0, "{fourcc:?} f2 px");
        assert!(
            r2.change.is_none(),
            "{fourcc:?} f2 should defer/skip whole-frame change cue when all tracks relock"
        );
        assert_bayer_corners(&out, 0, x0 + 2 * step, y0, side, "bayer f2");
        assert_bayer_corners(&out, 1, x1 - 2 * step, y1, side, "bayer f2");

        // 4. Sudden stop stays on direct_relock with 0 level_pixels and <= 0.15 px accuracy.
        let r_stop = det.apply_frame_into(&f2, &mut out).expect("bayer stop");
        assert_eq!(r_stop.direct_relock_hits, 2, "{fourcc:?} stop");
        assert_eq!(r_stop.level_pixels, 0);
        assert!(r_stop.change.is_none());
        assert_bayer_corners(&out, 0, x0 + 2 * step, y0, side, "bayer stop");

        // 5. Occlusion of tag 0: 0 hallucinations, deferred change cue runs on miss.
        let r_occ = det.apply_frame_into(&f_occ, &mut out).expect("bayer occ");
        assert_eq!(r_occ.direct_relock_hits, 1, "{fourcc:?} occ");
        assert!(
            r_occ.change.is_some(),
            "{fourcc:?} deferred change cue should run when a track misses"
        );
        let ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
        assert_eq!(ids, vec![1], "{fourcc:?} hallucinated occluded tag 0");
    }

    // 6. Textured Bayer8 FULL + tracked multi-core bit-for-bit determinism across
    //    parallel level + mask + contour/proposals + decode + validate + refine!
    let f_tex = multi_tag_bayer8_scene(
        FourCc::RGGB,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        720,
        &[(0, 140, 120, 12), (1, 900, 420, 12), (2, 520, 260, 12)],
        true,
    );
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let mut serial = TrackedTagDetector::new_fast_coarse(dict);
    let mut want = TrackedTagOutput::default();
    let sr = serial.apply_frame_into(&f_tex, &mut want).expect("serial");
    assert_eq!(want.validated.kept.items.len(), 3);
    for weights in [&[1u32][..], &[1, 1], &[5, 3, 1]] {
        let mut par = TrackedTagDetector::new_fast_coarse(dict);
        let mut got = TrackedTagOutput::default();
        let pr = par
            .apply_frame_into_with_executor(&f_tex, &mut got, &TestScopedExecutor(weights))
            .expect("par");
        assert_eq!(got.validated.kept, want.validated.kept, "tex {weights:?}");
        assert_eq!(got.refined, want.refined, "tex ref {weights:?}");
        assert_eq!(pr.candidate_quads, sr.candidate_quads, "tex q {weights:?}");
    }
}

/// Converts an R8 grayscale frame into packed 4:2:2 YUV (`YUYV`/`YVYU`/`UYVY`/`VYUY`)
/// with non-trivial varying chroma bytes, or packed 16-bit RGB565 (`FOURCC_RGB565` /
/// `FOURCC_RGB565_BE`) with slight color tint, returning `(packed_frame, r8_ref)`.
fn pack_r8_to_direct_format(r8: &FrameLease, fourcc: FourCc) -> (FrameLease, FrameLease) {
    let desc = r8.descriptor();
    let (w, h) = (desc.width as usize, desc.height as usize);
    let gray = r8.to_visible_vec().expect("r8 visible");
    let mut packed = vec![0u8; w * h * 2];
    let mut ref_luma = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let luma = gray[idx];
            let chroma = (((x * 13 + y * 29) & 0x7f) + 64) as u8;
            match fourcc {
                FourCc::YUYV | FourCc::YVYU => {
                    packed[idx * 2] = luma;
                    packed[idx * 2 + 1] = chroma;
                    ref_luma[idx] = luma;
                }
                FourCc::UYVY | FourCc::VYUY => {
                    packed[idx * 2] = chroma;
                    packed[idx * 2 + 1] = luma;
                    ref_luma[idx] = luma;
                }
                c if c == eidos_frame::FOURCC_RGB565 || c == eidos_frame::FOURCC_RGB565_BE => {
                    // Slight warm tint around luma so R, G, B are distinct channels.
                    let r = luma.saturating_add(4);
                    let g = luma;
                    let b = luma.saturating_sub(6);
                    let px = eidos_frame::rgb565::pack_rgb888(r, g, b);
                    let bytes = if c == eidos_frame::FOURCC_RGB565 {
                        px.to_le_bytes()
                    } else {
                        px.to_be_bytes()
                    };
                    packed[idx * 2..idx * 2 + 2].copy_from_slice(&bytes);
                    ref_luma[idx] = eidos_frame::rgb565::rgb565_to_luma_u8(px);
                }
                other => panic!("unexpected fourcc {other:?}"),
            }
        }
    }
    let packed_frame =
        eidos_frame::from_bytes(fourcc, desc.width, desc.height, &packed).expect("packed frame");
    let ref_frame =
        eidos_frame::from_bytes(FourCc::R8, desc.width, desc.height, &ref_luma).expect("ref r8");
    (packed_frame, ref_frame)
}

#[test]
fn yuyv_uyvy_rgb565_zero_copy_full_relock_occlusion_and_r8_parity() {
    let assert_parity = |got: &TrackedTagOutput, want: &TrackedTagOutput, label: &str| {
        assert_eq!(
            got.validated.kept.items.len(),
            want.validated.kept.items.len(),
            "{label}: tag count mismatch"
        );
        for (wi, wd) in want.validated.kept.items.iter().enumerate() {
            let gi = got
                .validated
                .kept
                .items
                .iter()
                .position(|d| d.id == wd.id)
                .unwrap_or_else(|| panic!("{label}: missing tag {}", wd.id));
            let gc = got.refined.items[gi].corners;
            let wc = want.refined.items[wi].corners;
            for (g, w) in gc.iter().zip(wc.iter()) {
                let err = ((g.x - w.x).powi(2) + (g.y - w.y).powi(2)).sqrt();
                assert!(
                    err <= 0.15,
                    "{label}: tag {} corner parity error {err:.4} px > 0.15 px (got={g:?}, r8={w:?})",
                    wd.id
                );
            }
        }
    };

    for (fourcc, kind, dict, cell, w, h, shift) in [
        (
            FourCc::YUYV,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::UYVY,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
        (
            FourCc::YVYU,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::VYUY,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            eidos_frame::FOURCC_RGB565,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
        (
            eidos_frame::FOURCC_RGB565_BE,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
    ] {
        let (x0, y0) = (100usize, 100usize);
        let (x1, y1) = (w - 260, h - 220);
        let step = 28usize;

        let r8_0 = multi_tag_scene(kind, w, h, &[(0, x0, y0, cell), (1, x1, y1, cell)]);
        let r8_1 = multi_tag_scene(
            kind,
            w,
            h,
            &[(0, x0 + step, y0, cell), (1, x1 - step, y1, cell)],
        );
        let r8_2 = multi_tag_scene(
            kind,
            w,
            h,
            &[(0, x0 + 2 * step, y0, cell), (1, x1 - 2 * step, y1, cell)],
        );
        let r8_occ = multi_tag_scene(kind, w, h, &[(1, x1 - 2 * step, y1, cell)]);

        let (f0, ref0) = pack_r8_to_direct_format(&r8_0, fourcc);
        let (f1, ref1) = pack_r8_to_direct_format(&r8_1, fourcc);
        let (f2, ref2) = pack_r8_to_direct_format(&r8_2, fourcc);
        let (f_occ, ref_occ) = pack_r8_to_direct_format(&r8_occ, fourcc);

        let make_det = || {
            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 16;
            TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift)
        };

        let mut det = make_det();
        let mut ref_det = make_det();
        let mut out = TrackedTagOutput::default();
        let mut ref_out = TrackedTagOutput::default();

        // 1. FULL discovery via fused box-downscale adaptive-mean: exact parity vs R8.
        let r0 = det.apply_frame_into(&f0, &mut out).expect("f0");
        let _ = ref_det.apply_frame_into(&ref0, &mut ref_out).expect("ref0");
        assert!(r0.plan.full_search.is_some());
        assert_eq!(out.validated.kept.items.len(), 2, "{fourcc:?} f0 count");
        assert_parity(&out, &ref_out, &format!("{fourcc:?} f0"));

        // 2. First pan step establishes velocity via ROI fallback, with exact parity vs R8.
        let r1 = det.apply_frame_into(&f1, &mut out).expect("f1");
        let _ = ref_det.apply_frame_into(&ref1, &mut ref_out).expect("ref1");
        assert!(r1.tracked_pass);
        assert_eq!(out.validated.kept.items.len(), 2, "{fourcc:?} f1 count");
        assert_parity(&out, &ref_out, &format!("{fourcc:?} f1"));

        // 3. Sustained pan stays on direct_relock: 0 level_pixels, deferred change cue skipped.
        let r2 = det.apply_frame_into(&f2, &mut out).expect("f2");
        let _ = ref_det.apply_frame_into(&ref2, &mut ref_out).expect("ref2");
        assert!(r2.tracked_pass);
        assert_eq!(r2.direct_relock_hits, 2, "{fourcc:?} f2 relock");
        assert_eq!(r2.level_pixels, 0, "{fourcc:?} f2 px");
        assert!(r2.change.is_none(), "{fourcc:?} f2 change");
        assert_parity(&out, &ref_out, &format!("{fourcc:?} f2"));

        // 4. Sudden stop stays on direct_relock with 0 level_pixels and <= 0.15 px parity.
        let r_stop = det.apply_frame_into(&f2, &mut out).expect("stop");
        let _ = ref_det
            .apply_frame_into(&ref2, &mut ref_out)
            .expect("ref_stop");
        assert_eq!(r_stop.direct_relock_hits, 2, "{fourcc:?} stop relock");
        assert_eq!(r_stop.level_pixels, 0, "{fourcc:?} stop px");
        assert!(r_stop.change.is_none(), "{fourcc:?} stop change");
        assert_parity(&out, &ref_out, &format!("{fourcc:?} stop"));

        // 5. Occlusion of tag 0: 0 hallucinations, deferred change cue triggers on miss.
        let r_occ = det.apply_frame_into(&f_occ, &mut out).expect("occ");
        let _ = ref_det
            .apply_frame_into(&ref_occ, &mut ref_out)
            .expect("ref_occ");
        assert_eq!(r_occ.direct_relock_hits, 1, "{fourcc:?} occ");
        assert!(r_occ.change.is_some(), "{fourcc:?} occ change");
        let ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
        assert_eq!(ids, vec![1], "{fourcc:?} hallucinated occluded tag 0");
    }

    // 6. Multi-core bit-for-bit determinism for YUYV and RGB565 on 720p shift=2 FULL.
    let r8_tex = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        720,
        &[(0, 140, 120, 12), (1, 900, 420, 12), (2, 520, 260, 12)],
    );
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    for fourcc in [FourCc::YUYV, eidos_frame::FOURCC_RGB565] {
        let (f_tex, _) = pack_r8_to_direct_format(&r8_tex, fourcc);
        let mut serial = TrackedTagDetector::new_fast_coarse(dict);
        let mut want = TrackedTagOutput::default();
        let sr = serial.apply_frame_into(&f_tex, &mut want).expect("serial");
        assert_eq!(want.validated.kept.items.len(), 3, "{fourcc:?} tex");
        for weights in [&[1u32][..], &[1, 1], &[5, 3, 1]] {
            let mut par = TrackedTagDetector::new_fast_coarse(dict);
            let mut got = TrackedTagOutput::default();
            let pr = par
                .apply_frame_into_with_executor(&f_tex, &mut got, &TestScopedExecutor(weights))
                .expect("par");
            assert_eq!(
                got.validated.kept, want.validated.kept,
                "{fourcc:?} {weights:?}"
            );
            assert_eq!(got.refined, want.refined, "{fourcc:?} ref {weights:?}");
            assert_eq!(
                pr.candidate_quads, sr.candidate_quads,
                "{fourcc:?} q {weights:?}"
            );
        }
    }
}

/// Packs an R8 luma frame into a strided, read-only YUV420 hardware-ISP style
/// buffer (`y_stride = width + 64`, 16-row macroblock vertical gap before
/// chroma planes filled with canary `0x5C`), testing zero-copy planar/semi-planar
/// YUV420 direct luma ingest.
fn pack_r8_to_strided_yuv420(r8: &FrameLease, fourcc: FourCc, stride_pad: usize) -> FrameLease {
    struct OwnedRoMemory(Vec<u8>);
    // SAFETY: `Vec<u8>` buffer lives for the lifetime of `OwnedRoMemory`, and
    // `cpu_writable()` returns `false`.
    #[allow(unsafe_code)]
    unsafe impl eidos_core::BufferMemory for OwnedRoMemory {
        fn kind(&self) -> eidos_core::MemoryKind {
            eidos_core::MemoryKind::Host
        }
        fn len(&self) -> usize {
            self.0.len()
        }
        fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
            core::ptr::NonNull::new(self.0.as_ptr().cast_mut())
        }
    }

    let desc = r8.descriptor();
    let (w, h) = (desc.width as usize, desc.height as usize);
    let y_stride = w + stride_pad;
    let padded_h = h + 16; // 16-row macroblock gap between Y and chroma planes.
    let y_len = y_stride * h;
    let chroma_off = y_stride * padded_h;
    let chroma_h = h / 2;
    let gray = r8.to_visible_vec().expect("r8 visible");

    if matches!(fourcc, FourCc::NV12 | FourCc::NV21) {
        let uv_len = y_stride * chroma_h;
        let mut buf = vec![0x5Cu8; chroma_off + uv_len];
        for y in 0..h {
            buf[y * y_stride..y * y_stride + w].copy_from_slice(&gray[y * w..(y + 1) * w]);
        }
        eidos_frame::yuv420_planes_in_memory(
            fourcc,
            desc.width,
            desc.height,
            &[
                eidos_core::PlaneLayout::new(0, y_stride, y_len),
                eidos_core::PlaneLayout::new(chroma_off, y_stride, uv_len),
            ],
            OwnedRoMemory(buf),
        )
        .expect("strided semi-planar yuv420")
    } else {
        let uv_stride = y_stride.div_ceil(2);
        let uv_len = uv_stride * chroma_h;
        let v_off = chroma_off + uv_len + 64;
        let mut buf = vec![0x5Cu8; v_off + uv_len];
        for y in 0..h {
            buf[y * y_stride..y * y_stride + w].copy_from_slice(&gray[y * w..(y + 1) * w]);
        }
        eidos_frame::yuv420_planes_in_memory(
            fourcc,
            desc.width,
            desc.height,
            &[
                eidos_core::PlaneLayout::new(0, y_stride, y_len),
                eidos_core::PlaneLayout::new(chroma_off, uv_stride, uv_len),
                eidos_core::PlaneLayout::new(v_off, uv_stride, uv_len),
            ],
            OwnedRoMemory(buf),
        )
        .expect("strided planar yuv420")
    }
}

#[test]
fn yuv420_nv12_nv21_i420_yv12_zero_copy_strided_full_relock_and_r8_bit_exact() {
    for (fourcc, kind, dict, cell, w, h, shift) in [
        (
            FourCc::NV12,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::NV21,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
        (
            FourCc::I420,
            ArucoDictionaryKind::AprilTag16h5,
            &eidos_aruco::dictionaries::DICT_APRILTAG_16H5,
            16usize,
            640usize,
            480usize,
            1u8,
        ),
        (
            FourCc::YV12,
            ArucoDictionaryKind::AprilTag36h11,
            &eidos_aruco::dictionaries::DICT_APRILTAG_36H11,
            12usize,
            1280usize,
            720usize,
            2u8,
        ),
    ] {
        let (x0, y0) = (100usize, 100usize);
        let (x1, y1) = (w - 260, h - 220);
        let step = 28usize;

        let r8_0 = multi_tag_scene(kind, w, h, &[(0, x0, y0, cell), (1, x1, y1, cell)]);
        let r8_1 = multi_tag_scene(
            kind,
            w,
            h,
            &[(0, x0 + step, y0, cell), (1, x1 - step, y1, cell)],
        );
        let r8_2 = multi_tag_scene(
            kind,
            w,
            h,
            &[(0, x0 + 2 * step, y0, cell), (1, x1 - 2 * step, y1, cell)],
        );
        let r8_occ = multi_tag_scene(kind, w, h, &[(1, x1 - 2 * step, y1, cell)]);

        let f0 = pack_r8_to_strided_yuv420(&r8_0, fourcc, 64);
        let f1 = pack_r8_to_strided_yuv420(&r8_1, fourcc, 64);
        let f2 = pack_r8_to_strided_yuv420(&r8_2, fourcc, 64);
        let f_occ = pack_r8_to_strided_yuv420(&r8_occ, fourcc, 64);

        let make_det = || {
            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 16;
            TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift)
        };

        let mut det = make_det();
        let mut ref_det = make_det();
        let mut out = TrackedTagOutput::default();
        let mut ref_out = TrackedTagOutput::default();

        // 1. FULL discovery: bit-for-bit identical to R8!
        let r0 = det.apply_frame_into(&f0, &mut out).expect("yuv420 f0");
        let _ = ref_det.apply_frame_into(&r8_0, &mut ref_out).expect("r8_0");
        assert!(r0.plan.full_search.is_some());
        assert_eq!(out.validated.kept, ref_out.validated.kept, "{fourcc:?} f0");
        assert_eq!(out.refined, ref_out.refined, "{fourcc:?} f0 ref");

        // 2. First pan step (ROI fallback): bit-for-bit identical to R8!
        let r1 = det.apply_frame_into(&f1, &mut out).expect("yuv420 f1");
        let _ = ref_det.apply_frame_into(&r8_1, &mut ref_out).expect("r8_1");
        assert!(r1.tracked_pass);
        assert_eq!(out.validated.kept, ref_out.validated.kept, "{fourcc:?} f1");
        assert_eq!(out.refined, ref_out.refined, "{fourcc:?} f1 ref");

        // 3. Sustained pan via direct_relock: 0 level_pixels, skipped change cue, bit-exact!
        let r2 = det.apply_frame_into(&f2, &mut out).expect("yuv420 f2");
        let _ = ref_det.apply_frame_into(&r8_2, &mut ref_out).expect("r8_2");
        assert_eq!(r2.direct_relock_hits, 2, "{fourcc:?} f2 relock");
        assert_eq!(r2.level_pixels, 0, "{fourcc:?} f2 px");
        assert!(r2.change.is_none(), "{fourcc:?} f2 change");
        assert_eq!(out.validated.kept, ref_out.validated.kept, "{fourcc:?} f2");
        assert_eq!(out.refined, ref_out.refined, "{fourcc:?} f2 ref");

        // 4. Occlusion of tag 0: 0 hallucinations, deferred change cue triggers on miss.
        let r_occ = det.apply_frame_into(&f_occ, &mut out).expect("yuv420 occ");
        let _ = ref_det
            .apply_frame_into(&r8_occ, &mut ref_out)
            .expect("r8_occ");
        assert_eq!(r_occ.direct_relock_hits, 1, "{fourcc:?} occ");
        assert!(r_occ.change.is_some(), "{fourcc:?} occ change");
        assert_eq!(out.validated.kept, ref_out.validated.kept, "{fourcc:?} occ");

        // 5. Verify chroma canary bytes remain 100% untouched.
        for plane in f0.planes().iter().skip(1) {
            assert!(
                plane.data().iter().all(|&b| b == 0x5C),
                "{fourcc:?} chroma plane was modified"
            );
        }
    }

    // 6. Multi-core bit-for-bit determinism on strided NV12 & I420 at 720p shift=2 FULL.
    let r8_tex = multi_tag_scene(
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        720,
        &[(0, 140, 120, 12), (1, 900, 420, 12), (2, 520, 260, 12)],
    );
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    for fourcc in [FourCc::NV12, FourCc::I420] {
        let f_tex = pack_r8_to_strided_yuv420(&r8_tex, fourcc, 64);
        let mut serial = TrackedTagDetector::new_fast_coarse(dict);
        let mut want = TrackedTagOutput::default();
        let sr = serial.apply_frame_into(&f_tex, &mut want).expect("serial");
        assert_eq!(want.validated.kept.items.len(), 3, "{fourcc:?} tex");
        for weights in [&[1u32][..], &[1, 1], &[5, 3, 1]] {
            let mut par = TrackedTagDetector::new_fast_coarse(dict);
            let mut got = TrackedTagOutput::default();
            let pr = par
                .apply_frame_into_with_executor(&f_tex, &mut got, &TestScopedExecutor(weights))
                .expect("par");
            assert_eq!(
                got.validated.kept, want.validated.kept,
                "{fourcc:?} {weights:?}"
            );
            assert_eq!(got.refined, want.refined, "{fourcc:?} ref {weights:?}");
            assert_eq!(
                pr.candidate_quads, sr.candidate_quads,
                "{fourcc:?} q {weights:?}"
            );
        }
    }
}

#[test]
fn five_tag_bggr8_16h5_new_fast_dual_core_zero_copy_and_no_probation_leak() {
    let tags0 = [
        (3u32, 36usize, 44usize, 14usize),
        (6, 220, 48, 14),
        (8, 430, 52, 14),
        (7, 110, 270, 14),
        (1, 390, 265, 14),
    ];
    let tags1: [(u32, usize, usize, usize); 5] =
        core::array::from_fn(|i| (tags0[i].0, tags0[i].1 + 2, tags0[i].2 + 1, tags0[i].3));
    let f0 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag16h5,
        640,
        480,
        &tags0,
        true,
    );
    let f1 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag16h5,
        640,
        480,
        &tags1,
        true,
    );

    let mut serial = TrackedTagDetector::new_fast(&eidos_aruco::dictionaries::DICT_APRILTAG_16H5);
    assert!(!serial.probation_pass());
    let (mut w0, mut w1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
    let sr0 = serial.apply_frame_into(&f0, &mut w0).expect("s0");
    let sr1 = serial.apply_frame_into(&f1, &mut w1).expect("s1");
    assert!(sr0.plan.full_search.is_some());
    assert_eq!(w0.validated.kept.items.len(), 5);
    assert!(sr1.tracked_pass);
    assert_eq!(sr1.direct_relock_hits, 5);
    assert_eq!(sr1.level_pixels, 0);
    assert_eq!(sr1.probation_added, 0);
    assert!(sr1.change.is_none());
    assert_eq!(w1.validated.kept.items.len(), 5);

    // Verify sub-pixel corner accuracy <= 0.15 px on all 5 BGGR8 tags after relock.
    let side = 6.0 * 14.0;
    for &(id, x, y, _) in &tags1 {
        let idx = w1
            .validated
            .kept
            .items
            .iter()
            .position(|d| d.id == id)
            .unwrap_or_else(|| panic!("missing tag {id}"));
        let c = w1.refined.items[idx].corners;
        let expected = [
            (x as f32 - 0.5, y as f32 - 0.5),
            (x as f32 - 0.5 + side, y as f32 - 0.5),
            (x as f32 - 0.5 + side, y as f32 - 0.5 + side),
            (x as f32 - 0.5, y as f32 - 0.5 + side),
        ];
        for (got, (ex, ey)) in c.iter().zip(expected) {
            let err = ((got.x - ex).powi(2) + (got.y - ey).powi(2)).sqrt();
            assert!(
                err <= 0.15,
                "bggr8 5-tag relock id={id} corner err {err:.3} px > 0.15 px"
            );
        }
    }

    // Verify dual-core (&[1, 1]) matches serial bit-for-bit and honors 24-frame cadence.
    let mut par = TrackedTagDetector::new_fast(&eidos_aruco::dictionaries::DICT_APRILTAG_16H5);
    let exec = TestScopedExecutor(&[1, 1]);
    let (mut g0, mut g1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
    let pr0 = par
        .apply_frame_into_with_executor(&f0, &mut g0, &exec)
        .expect("p0");
    let pr1 = par
        .apply_frame_into_with_executor(&f1, &mut g1, &exec)
        .expect("p1");
    assert_eq!(g0.validated.kept, w0.validated.kept);
    assert_eq!(g0.refined, w0.refined);
    assert_eq!(g1.validated.kept, w1.validated.kept);
    assert_eq!(g1.refined, w1.refined);
    assert_eq!(pr0.candidate_quads, sr0.candidate_quads);
    assert_eq!(pr1.direct_relock_hits, 5);
    assert_eq!(pr1.level_pixels, 0);

    // Frames 2..23 stay on zero-pixel direct relock; frame 24 triggers scheduled refresh.
    let mut out = TrackedTagOutput::default();
    for frame_idx in 2..24usize {
        let rep = par
            .apply_frame_into_with_executor(&f1, &mut out, &exec)
            .expect("tracked");
        assert!(
            rep.tracked_pass && rep.plan.full_search.is_none(),
            "frame {frame_idx} unexpectedly triggered full search: {rep:?}"
        );
        assert_eq!(rep.direct_relock_hits, 5, "frame {frame_idx}");
        assert_eq!(rep.level_pixels, 0, "frame {frame_idx}");
    }
    let rep24 = par
        .apply_frame_into_with_executor(&f1, &mut out, &exec)
        .expect("refresh");
    assert!(rep24.plan.full_search.is_some());
}

#[test]
fn hd720_and_1296x972_bggr8_five_small_tags_coarse_and_side_balanced_dual_core() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    // Test both 720p (1280x720 -> 320x180 at shift=2) and 1296x972 (odd height 324x243 at shift=2,
    // width 648 at shift=1) with 5 mixed-size wall tags including small 36 px (cell=6) tags!
    for (w, h, tags0) in [
        (
            1280usize,
            720usize,
            [
                (3u32, 90usize, 80usize, 6usize), // 36 px small wall tag (9 level px at shift=2)
                (6, 420, 110, 8),                 // 48 px
                (8, 920, 96, 10),                 // 60 px
                (7, 260, 480, 12),                // 72 px
                (1, 860, 460, 16),                // 96 px
            ],
        ),
        (
            1296usize,
            972usize,
            [
                (3u32, 84usize, 92usize, 6usize), // 36 px small wall tag
                (6, 460, 130, 8),                 // 48 px
                (8, 960, 112, 10),                // 60 px
                (7, 240, 680, 12),                // 72 px
                (1, 900, 650, 16),                // 96 px
            ],
        ),
    ] {
        let tags1: [(u32, usize, usize, usize); 5] =
            core::array::from_fn(|i| (tags0[i].0, tags0[i].1 + 2, tags0[i].2 + 1, tags0[i].3));
        let f0 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            w,
            h,
            &tags0,
            true,
        );
        let f1 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            w,
            h,
            &tags1,
            true,
        );

        for shift in [1u8, 2u8] {
            let make = || {
                if shift == 2 {
                    TrackedTagDetector::new_fast_coarse(dict)
                } else {
                    TrackedTagDetector::new_fast(dict)
                }
            };
            let mut serial = make();
            let (mut w0, mut w1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
            let sr0 = serial.apply_frame_into(&f0, &mut w0).expect("s0");
            let sr1 = serial.apply_frame_into(&f1, &mut w1).expect("s1");
            assert!(sr0.plan.full_search.is_some());
            assert_eq!(
                w0.validated.kept.items.len(),
                5,
                "{w}x{h} shift={shift} f0 full missed small tags"
            );
            assert!(sr1.tracked_pass);
            assert_eq!(sr1.direct_relock_hits, 5, "{w}x{h} shift={shift} f1 relock");
            assert_eq!(sr1.level_pixels, 0, "{w}x{h} shift={shift} f1 px");
            assert_eq!(w1.validated.kept.items.len(), 5);

            // Side-balanced multi-core relock (5 tags -> 10+10 sides on 2 cores!) must
            // match serial bit-for-bit across symmetric and asymmetric weight splits.
            for weights in [&[1u32, 1][..], &[5, 3, 1], &[1, 1, 1, 1]] {
                let mut par = make();
                let exec = TestScopedExecutor(weights);
                let (mut g0, mut g1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
                let pr0 = par
                    .apply_frame_into_with_executor(&f0, &mut g0, &exec)
                    .expect("p0");
                let pr1 = par
                    .apply_frame_into_with_executor(&f1, &mut g1, &exec)
                    .expect("p1");
                assert_eq!(
                    g0.validated.kept, w0.validated.kept,
                    "{w}x{h} s={shift} {weights:?}"
                );
                assert_eq!(g0.refined, w0.refined, "{w}x{h} s={shift} {weights:?}");
                assert_eq!(
                    g1.validated.kept, w1.validated.kept,
                    "{w}x{h} s={shift} {weights:?}"
                );
                assert_eq!(g1.refined, w1.refined, "{w}x{h} s={shift} {weights:?}");
                assert_eq!(pr0.candidate_quads, sr0.candidate_quads);
                assert_eq!(pr1.direct_relock_hits, 5);
                assert_eq!(pr1.level_pixels, 0);
            }
        }
    }

    // Also verify single-tag (N=1 -> 2+2 sides) and 3-tag (N=3 -> 6+6 sides)
    // side-balanced relock matches serial bit-for-bit on 2 cores.
    for count in [1usize, 3] {
        let all_tags = [
            (3u32, 120usize, 100usize, 10usize),
            (6, 520, 140, 12),
            (8, 900, 420, 14),
        ];
        let t0 = &all_tags[..count];
        let t1: Vec<_> = t0
            .iter()
            .map(|&(id, x, y, c)| (id, x + 2, y + 1, c))
            .collect();
        let f0 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            1280,
            720,
            t0,
            true,
        );
        let f1 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            1280,
            720,
            &t1,
            true,
        );
        let mut serial = TrackedTagDetector::new_fast_coarse(dict);
        let (mut w0, mut w1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        serial.apply_frame_into(&f0, &mut w0).expect("s0");
        let sr1 = serial.apply_frame_into(&f1, &mut w1).expect("s1");
        assert_eq!(sr1.direct_relock_hits, count);

        let mut par = TrackedTagDetector::new_fast_coarse(dict);
        let exec = TestScopedExecutor(&[1, 1]);
        let (mut g0, mut g1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        par.apply_frame_into_with_executor(&f0, &mut g0, &exec)
            .expect("p0");
        let pr1 = par
            .apply_frame_into_with_executor(&f1, &mut g1, &exec)
            .expect("p1");
        assert_eq!(pr1.direct_relock_hits, count);
        assert_eq!(g1.validated.kept, w1.validated.kept, "N={count}");
        assert_eq!(g1.refined, w1.refined, "N={count} ref");
    }
}

#[test]
#[ignore = "timing microbench for 5-tag 640x480/1280x720/1296x972 BGGR8 vs GREY new_fast"]
#[allow(clippy::print_stderr)]
fn bench_five_tag_bggr8_vs_r8_new_fast() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    for (w, h, tags0) in [
        (
            640usize,
            480usize,
            [
                (3u32, 36usize, 44usize, 14usize),
                (6, 220, 48, 14),
                (8, 430, 52, 14),
                (7, 110, 270, 14),
                (1, 390, 265, 14),
            ],
        ),
        (
            1280usize,
            720usize,
            [
                (3u32, 90usize, 80usize, 6usize),
                (6, 420, 110, 8),
                (8, 920, 96, 10),
                (7, 260, 480, 12),
                (1, 860, 460, 16),
            ],
        ),
        (
            1296usize,
            972usize,
            [
                (3u32, 84usize, 92usize, 6usize),
                (6, 460, 130, 8),
                (8, 960, 112, 10),
                (7, 240, 680, 12),
                (1, 900, 650, 16),
            ],
        ),
    ] {
        let tags1: [(u32, usize, usize, usize); 5] =
            core::array::from_fn(|i| (tags0[i].0, tags0[i].1 + 2, tags0[i].2 + 1, tags0[i].3));
        let f0 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            w,
            h,
            &tags0,
            true,
        );
        let f1 = multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            w,
            h,
            &tags1,
            true,
        );
        let mut out = TrackedTagOutput::default();
        for shift in [1u8, 2u8] {
            if w == 640 && shift == 2 {
                continue;
            }
            let mut det_full = TrackedTagDetector::new_fast(dict).with_level_shift(shift);
            det_full.apply_frame_into(&f0, &mut out).expect("warm");
            let full_iters = 20usize;
            let tf = std::time::Instant::now();
            for _ in 0..full_iters {
                det_full.request_full_search();
                det_full.apply_frame_into(&f0, &mut out).expect("full");
                assert_eq!(out.validated.kept.items.len(), 5);
            }
            let full_us = tf.elapsed().as_secs_f64() * 1e6 / full_iters as f64;

            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 10_000;
            let mut det =
                TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift);
            det.apply_frame_into(&f0, &mut out).expect("warm0");
            det.apply_frame_into(&f1, &mut out).expect("warm1");
            let iters = 300usize;
            let t0 = std::time::Instant::now();
            for i in 0..iters {
                let f = if i & 1 == 0 { &f0 } else { &f1 };
                let r = det.apply_frame_into(f, &mut out).expect("relock");
                assert_eq!(r.direct_relock_hits, 5);
            }
            let relock_us = t0.elapsed().as_secs_f64() * 1e6 / iters as f64;
            let stream_avg = (23.0 * relock_us + full_us) / 24.0;
            eprintln!(
                "BGGR8 {w}x{h} shift={shift} 5-tag serial: full={full_us:.1} us, relock={relock_us:.1} us ({:.1} us/tag), 24f_avg={stream_avg:.1} us",
                relock_us / 5.0
            );
        }
    }
}

#[test]
fn dense_36tag_board_1280x960_bggr8_recall_relock_and_no_flicker_cascade() {
    // 6x6 = 36 dense AprilTag 36h11 tags on 1280x960 BGGR8 (exceeds legacy max_tracks=32).
    // Test both 32 px tags (cell=4 px, tight 20 px pitch gap) at shift=1 and shift=2,
    // plus small 24 px (cell=3 px) dense tags at shift=1.
    let dict36 = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let make_grid =
        |cell: usize, gap: usize, dx: usize, dy: usize| -> Vec<(u32, usize, usize, usize)> {
            let side = 8 * cell;
            let pitch = side + gap;
            let x0 = (1280 - (6 * pitch - gap)) / 2 + dx;
            let y0 = (960 - (6 * pitch - gap)) / 2 + dy;
            let mut tags = Vec::with_capacity(36);
            for row in 0..6usize {
                for col in 0..6usize {
                    let id = (row * 6 + col) as u32;
                    tags.push((id, x0 + col * pitch, y0 + row * pitch, cell));
                }
            }
            tags
        };

    // 1. 36 tags (32 px each, cell=4) at shift=1 and shift=2 (scaled quad thresholds!).
    let tags32_0 = make_grid(4, 24, 0, 0);
    let tags32_1 = make_grid(4, 24, 2, 1);
    let f0 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        960,
        &tags32_0,
        true,
    );
    let f1 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        960,
        &tags32_1,
        true,
    );
    for shift in [1u8, 2u8] {
        let make = || TrackedTagDetector::new_fast(dict36).with_level_shift(shift);
        let mut serial = make();
        assert!(serial.tracker().config().max_tracks >= 64);
        let (mut w0, mut w1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        let sr0 = serial.apply_frame_into(&f0, &mut w0).expect("36tag f0");
        let sr1 = serial.apply_frame_into(&f1, &mut w1).expect("36tag f1");
        assert!(sr0.plan.full_search.is_some());
        assert_eq!(
            sr0.update.overflow, 0,
            "shift={shift} overflowed max_tracks"
        );
        assert_eq!(w0.validated.kept.items.len(), 36, "shift={shift} f0 recall");
        assert!(sr1.tracked_pass);
        assert_eq!(sr1.direct_relock_hits, 36, "shift={shift} f1 relock");
        assert_eq!(sr1.level_pixels, 0, "shift={shift} f1 px");
        assert_eq!(w1.validated.kept.items.len(), 36);

        // Dual-core (&[1, 1]) matches serial bit-for-bit across all 36 tags.
        let mut par = make();
        let exec = TestScopedExecutor(&[1, 1]);
        let (mut g0, mut g1) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        par.apply_frame_into_with_executor(&f0, &mut g0, &exec)
            .expect("par f0");
        let pr1 = par
            .apply_frame_into_with_executor(&f1, &mut g1, &exec)
            .expect("par f1");
        assert_eq!(g0.validated.kept, w0.validated.kept, "shift={shift} f0 par");
        assert_eq!(g1.validated.kept, w1.validated.kept, "shift={shift} f1 par");
        assert_eq!(g1.refined, w1.refined, "shift={shift} f1 ref par");
        assert_eq!(pr1.direct_relock_hits, 36);
    }

    // 2. Small 24 px (cell=3) 36-tag dense board at shift=1: full 36/36 recall & relock,
    //    and a 1-frame flicker on 1 of 36 tags does NOT cascade into a full search!
    let tags24_0 = make_grid(3, 18, 0, 0);
    let tags24_1 = make_grid(3, 18, 1, 1);
    let tags24_flicker: Vec<_> = tags24_1.iter().copied().skip(1).collect(); // 35 of 36
    let s0 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        960,
        &tags24_0,
        true,
    );
    let s1 = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        960,
        &tags24_1,
        true,
    );
    let s_flick = multi_tag_bayer8_scene(
        FourCc::BGGR,
        ArucoDictionaryKind::AprilTag36h11,
        1280,
        960,
        &tags24_flicker,
        true,
    );
    let mut det = TrackedTagDetector::new_fast(dict36);
    let exec = TestScopedExecutor(&[1, 1]);
    let mut out = TrackedTagOutput::default();
    let r0 = det
        .apply_frame_into_with_executor(&s0, &mut out, &exec)
        .expect("s0");
    assert_eq!(out.validated.kept.items.len(), 36, "24px 36-tag f0");
    assert_eq!(r0.update.overflow, 0);
    let r1 = det
        .apply_frame_into_with_executor(&s1, &mut out, &exec)
        .expect("s1");
    assert_eq!(r1.direct_relock_hits, 36, "24px 36-tag f1");
    let r_flick = det
        .apply_frame_into_with_executor(&s_flick, &mut out, &exec)
        .expect("flicker");
    assert_eq!(r_flick.direct_relock_hits, 35);
    assert_eq!(out.validated.kept.items.len(), 35);
    // Next frame must STAY tracked (no 1-frame flicker full-search cascade!).
    let r_after = det
        .apply_frame_into_with_executor(&s1, &mut out, &exec)
        .expect("after flicker");
    assert!(
        r_after.tracked_pass && r_after.plan.full_search.is_none(),
        "single-tag 1-frame flicker cascaded into full search: {r_after:?}"
    );
    assert_eq!(out.validated.kept.items.len(), 36);
}

#[test]
#[ignore = "timing microbench for 36-tag dense board at 1280x960 BGGR8"]
#[allow(clippy::print_stderr)]
fn bench_dense_36tag_1280x960_bggr8() {
    let dict36 = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let dict16 = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let make_grid = |rows: usize,
                     cols: usize,
                     cells_per_tag: usize,
                     cell: usize,
                     gap: usize,
                     dx: usize,
                     dy: usize|
     -> Vec<(u32, usize, usize, usize)> {
        let side = cells_per_tag * cell;
        let pitch = side + gap;
        let x0 = (1280 - (cols * pitch - gap)) / 2 + dx;
        let y0 = (960 - (rows * pitch - gap)) / 2 + dy;
        let mut tags = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                tags.push(((r * cols + c) as u32, x0 + c * pitch, y0 + r * pitch, cell));
            }
        }
        tags
    };

    for (label, kind, dict, rows, cols, cpt, cell, gap, shift) in [
        (
            "36h11 36-tag 32px",
            ArucoDictionaryKind::AprilTag36h11,
            dict36,
            6,
            6,
            8,
            4,
            24,
            1u8,
        ),
        (
            "36h11 36-tag 32px",
            ArucoDictionaryKind::AprilTag36h11,
            dict36,
            6,
            6,
            8,
            4,
            24,
            2u8,
        ),
        (
            "36h11 36-tag 24px",
            ArucoDictionaryKind::AprilTag36h11,
            dict36,
            6,
            6,
            8,
            3,
            18,
            1u8,
        ),
        (
            "16h5  30-tag 30px",
            ArucoDictionaryKind::AprilTag16h5,
            dict16,
            5,
            6,
            6,
            5,
            24,
            1u8,
        ),
        (
            "16h5  30-tag 30px",
            ArucoDictionaryKind::AprilTag16h5,
            dict16,
            5,
            6,
            6,
            5,
            24,
            2u8,
        ),
    ] {
        let n = rows * cols;
        let t0 = make_grid(rows, cols, cpt, cell, gap, 0, 0);
        let t1 = make_grid(rows, cols, cpt, cell, gap, 2, 1);
        let f0 = multi_tag_bayer8_scene(FourCc::BGGR, kind, 1280, 960, &t0, true);
        let f1 = multi_tag_bayer8_scene(FourCc::BGGR, kind, 1280, 960, &t1, true);
        let mut out = TrackedTagOutput::default();
        let mut det = TrackedTagDetector::new_fast(dict).with_level_shift(shift);
        det.apply_frame_into(&f0, &mut out).expect("warm");
        let full_count = out.validated.kept.items.len();

        let full_iters = 10usize;
        let tf = std::time::Instant::now();
        for _ in 0..full_iters {
            det.request_full_search();
            det.apply_frame_into(&f0, &mut out).expect("full");
        }
        let full_us = tf.elapsed().as_secs_f64() * 1e6 / full_iters as f64;

        let mut cfg = TrackedTagConfig::FAST_TRACK;
        cfg.tracking.full_search_every = 10_000;
        let mut det_r =
            TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift);
        det_r.apply_frame_into(&f0, &mut out).expect("w0");
        det_r.apply_frame_into(&f1, &mut out).expect("w1");
        let iters = 100usize;
        let tr = std::time::Instant::now();
        let mut relocked = 0usize;
        for i in 0..iters {
            let f = if i & 1 == 0 { &f0 } else { &f1 };
            let r = det_r.apply_frame_into(f, &mut out).expect("relock");
            relocked = r.direct_relock_hits;
        }
        let relock_us = tr.elapsed().as_secs_f64() * 1e6 / iters as f64;
        let avg_24 = (23.0 * relock_us + full_us) / 24.0;
        eprintln!(
            "BGGR8 1280x960 {label} shift={shift}: recall={full_count}/{n} relock={relocked}/{n} full={full_us:.0} us, relock={relock_us:.1} us ({:.1} us/tag), 24f_avg={avg_24:.1} us",
            relock_us / n as f64
        );
    }
}

#[test]
#[ignore = "timing microbench comparing UYVY/RGB565/BGGR8/GREY8 at 1280x960 & 1280x720"]
#[allow(clippy::print_stderr)]
fn bench_isp_uyvy_rgb565_vs_bggr8_grey8() {
    let dict36 = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let dict16 = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let make_grid = |w: usize,
                     h: usize,
                     rows: usize,
                     cols: usize,
                     cpt: usize,
                     cell: usize,
                     gap: usize,
                     dx: usize,
                     dy: usize|
     -> Vec<(u32, usize, usize, usize)> {
        let side = cpt * cell;
        let pitch = side + gap;
        let x0 = (w - (cols * pitch - gap)) / 2 + dx;
        let y0 = (h - (rows * pitch - gap)) / 2 + dy;
        let mut tags = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                tags.push(((r * cols + c) as u32, x0 + c * pitch, y0 + r * pitch, cell));
            }
        }
        tags
    };

    let five_720 = vec![
        (3u32, 90usize, 80usize, 8usize),
        (6, 420, 110, 10),
        (8, 920, 96, 12),
        (7, 260, 480, 12),
        (1, 860, 460, 14),
    ];
    let five_960 = vec![
        (3u32, 90usize, 90usize, 8usize),
        (6, 440, 130, 10),
        (8, 920, 112, 12),
        (7, 240, 660, 12),
        (1, 860, 640, 14),
    ];
    let grid36_960 = make_grid(1280, 960, 6, 6, 8, 4, 24, 0, 0);
    let grid30_960 = make_grid(1280, 960, 5, 6, 6, 5, 24, 0, 0);

    #[allow(clippy::type_complexity)]
    let scenarios: &[(
        &str,
        usize,
        usize,
        ArucoDictionaryKind,
        &eidos_aruco::ArucoDictionary,
        &[(u32, usize, usize, usize)],
        u8,
    )] = &[
        (
            "1280x720  5-tag 16h5  s=2",
            1280,
            720,
            ArucoDictionaryKind::AprilTag16h5,
            dict16,
            &five_720,
            2,
        ),
        (
            "1280x960  5-tag 16h5  s=2",
            1280,
            960,
            ArucoDictionaryKind::AprilTag16h5,
            dict16,
            &five_960,
            2,
        ),
        (
            "1280x960 36-tag 36h11 s=2",
            1280,
            960,
            ArucoDictionaryKind::AprilTag36h11,
            dict36,
            &grid36_960,
            2,
        ),
        (
            "1280x960 30-tag 16h5  s=2",
            1280,
            960,
            ArucoDictionaryKind::AprilTag16h5,
            dict16,
            &grid30_960,
            2,
        ),
        (
            "1280x960 36-tag 36h11 s=1",
            1280,
            960,
            ArucoDictionaryKind::AprilTag36h11,
            dict36,
            &grid36_960,
            1,
        ),
    ];

    for &(label, w, h, kind, dict, tags0, shift) in scenarios {
        let tags1: Vec<_> = tags0
            .iter()
            .map(|&(id, x, y, c)| (id, x + 2, y + 1, c))
            .collect();
        let r8_0 = multi_tag_scene(kind, w, h, tags0);
        let r8_1 = multi_tag_scene(kind, w, h, &tags1);
        let bggr_0 = multi_tag_bayer8_scene(FourCc::BGGR, kind, w, h, tags0, false);
        let bggr_1 = multi_tag_bayer8_scene(FourCc::BGGR, kind, w, h, &tags1, false);
        let (uyvy_0, _) = pack_r8_to_direct_format(&r8_0, FourCc::UYVY);
        let (uyvy_1, _) = pack_r8_to_direct_format(&r8_1, FourCc::UYVY);
        let (rgbp_0, _) = pack_r8_to_direct_format(&r8_0, eidos_frame::FOURCC_RGB565);
        let (rgbp_1, _) = pack_r8_to_direct_format(&r8_1, eidos_frame::FOURCC_RGB565);

        let n = tags0.len();
        let mut out = TrackedTagOutput::default();
        for (fmt_name, f0, f1) in [
            ("GREY8 ", &r8_0, &r8_1),
            ("BGGR8 ", &bggr_0, &bggr_1),
            ("UYVY  ", &uyvy_0, &uyvy_1),
            ("RGB565", &rgbp_0, &rgbp_1),
        ] {
            let mut det_f = TrackedTagDetector::new_fast(dict).with_level_shift(shift);
            det_f.apply_frame_into(f0, &mut out).expect("warm");
            let recall = out.validated.kept.items.len();
            let full_iters = 12usize;
            let tf = std::time::Instant::now();
            for _ in 0..full_iters {
                det_f.request_full_search();
                det_f.apply_frame_into(f0, &mut out).expect("full");
            }
            let full_us = tf.elapsed().as_secs_f64() * 1e6 / full_iters as f64;

            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = 10_000;
            let mut det_r =
                TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(shift);
            det_r.apply_frame_into(f0, &mut out).expect("w0");
            det_r.apply_frame_into(f1, &mut out).expect("w1");
            let iters = 100usize;
            let tr = std::time::Instant::now();
            let mut hits = 0usize;
            for i in 0..iters {
                let f = if i & 1 == 0 { f0 } else { f1 };
                let r = det_r.apply_frame_into(f, &mut out).expect("relock");
                hits = r.direct_relock_hits;
            }
            let relock_us = tr.elapsed().as_secs_f64() * 1e6 / iters as f64;
            let avg24 = (23.0 * relock_us + full_us) / 24.0;
            eprintln!(
                "{label} | {fmt_name}: recall={recall}/{n} relock={hits}/{n} full={full_us:6.0} us | relock={relock_us:5.1} us ({:4.1} us/tag) | 24f_avg={avg24:5.1} us",
                relock_us / n as f64
            );
        }
    }
}

#[test]
fn discovery_slices_eliminates_full_searches_and_recalls_boundary_appearing_disappearing_tags() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 960usize);
    // Include tags straddling exact slice seams (y = 160, 320, 480, 640, 800 for slices=6)
    // to prove the vertical overlap never drops a straddling tag!
    let base_tags: Vec<(u32, usize, usize, usize)> = vec![
        (1, 120, 140, 8),  // straddles y=160 seam (y=140..188)
        (2, 480, 296, 10), // straddles y=320 seam (y=296..356)
        (3, 860, 452, 12), // straddles y=480 seam (y=452..524)
        (4, 240, 620, 10), // straddles y=640 seam (y=620..680)
        (5, 820, 770, 12), // straddles y=800 seam (y=770..842)
    ];
    let with_new_tag: Vec<(u32, usize, usize, usize)> = {
        let mut t = base_tags.clone();
        t.push((9, 600, 120, 10)); // new tag appearing mid-stream
        t
    };
    let with_removed_tag: Vec<(u32, usize, usize, usize)> = with_new_tag
        .iter()
        .copied()
        .filter(|&(id, _, _, _)| id != 3)
        .collect();

    let r8_base = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &base_tags);
    let r8_new = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &with_new_tag);
    let r8_rem = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &with_removed_tag);
    let (uyvy_base, _) = pack_r8_to_direct_format(&r8_base, FourCc::UYVY);
    let (uyvy_new, _) = pack_r8_to_direct_format(&r8_new, FourCc::UYVY);
    let (uyvy_rem, _) = pack_r8_to_direct_format(&r8_rem, FourCc::UYVY);

    let mut det = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(6)
        .with_max_discovery_quads_per_slice(24);
    let mut out = TrackedTagOutput::default();

    // Frames 0..6: complete 1 full slice sweep -> all 5 seam-straddling tags discovered with 0 full searches.
    for f in 0..6 {
        let rep = det.apply_frame_into(&uyvy_base, &mut out).expect("base");
        assert!(
            rep.plan.full_search.is_none(),
            "frame {f} must never trigger monolithic full search"
        );
        assert_eq!(rep.discovery_slice, Some((f % 6) as u8));
    }
    let mut ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![1, 2, 3, 4, 5],
        "all 5 seam tags discovered in <= 6 frames"
    );

    // Frames 6..12: new tag #9 appears -> must be picked up within <= 6 frames with 0 full searches.
    let mut found_9_at = None;
    for step in 0..6 {
        let rep = det.apply_frame_into(&uyvy_new, &mut out).expect("new");
        assert!(rep.plan.full_search.is_none());
        if out.validated.kept.items.iter().any(|d| d.id == 9) && found_9_at.is_none() {
            found_9_at = Some(step);
        }
    }
    assert!(
        found_9_at.is_some(),
        "new tag #9 must be discovered within 1 sweep of 6 slices"
    );
    let mut ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![1, 2, 3, 4, 5, 9]);

    // Frames 12..22: tag #3 disappears -> remaining 5 stay locked, tag #3 drops cleanly, 0 full searches!
    for step in 0..10 {
        let rep = det.apply_frame_into(&uyvy_rem, &mut out).expect("rem");
        assert!(
            rep.plan.full_search.is_none(),
            "disappearing tag at step {step} must never trigger monolithic full search"
        );
    }
    let mut ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![1, 2, 4, 5, 9]);

    // Dense clutter test: stamp 350+ high-contrast hollow squares across the
    // background and verify discovery_slices + RunComponentFilter (tracked skip
    // boxes + max_kept component cap) still recalls all 5 tags with 0 fulls!
    let mut cluttered_r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &base_tags);
    {
        let mut w_view = cluttered_r8.write().expect("writable");
        let plane = w_view.plane(0).expect("plane0");
        let stride = plane.stride;
        let data = plane.data;
        for gy in (24..h - 32).step_by(40) {
            for gx in (24..w - 32).step_by(40) {
                let near_tag = base_tags.iter().any(|&(_, tx, ty, c)| {
                    let s = c * 6 + 24;
                    gx + 24 >= tx.saturating_sub(16)
                        && gx <= tx + s
                        && gy + 24 >= ty.saturating_sub(16)
                        && gy <= ty + s
                });
                if near_tag {
                    continue;
                }
                for dy in 0..20usize {
                    let row = (gy + dy) * stride;
                    for dx in 0..20usize {
                        let border = !(4..16).contains(&dy) || !(4..16).contains(&dx);
                        data[row + gx + dx] = if border { 24 } else { 225 };
                    }
                }
            }
        }
    }
    let (cluttered_uyvy, _) = pack_r8_to_direct_format(&cluttered_r8, FourCc::UYVY);
    let mut det_clutter = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(6)
        .with_max_discovery_quads_per_slice(24);
    for f in 0..8 {
        let rep = det_clutter
            .apply_frame_into(&cluttered_uyvy, &mut out)
            .expect("cluttered");
        assert!(
            rep.plan.full_search.is_none(),
            "clutter frame {f} full search"
        );
    }
    let mut c_ids: Vec<u32> = out.validated.kept.items.iter().map(|d| d.id).collect();
    c_ids.sort_unstable();
    assert_eq!(
        c_ids,
        vec![1, 2, 3, 4, 5],
        "discovery_slices + RunComponentFilter must recall all 5 tags in dense background clutter"
    );

    // Multi-core (worker_count = 2) regression test: exercises parallel
    // `apply_box_downscaled_compact_runs_row_range_with_executor` sub-band
    // merging across all 6 slices on 1280x960 UYVY (`level_shift = 2`) and
    // verifies bit-exact parity with serial `InlineExecutor`.
    let exec2 = TestScopedExecutor(&[1, 1]);
    let mut det_par = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(6)
        .with_max_discovery_quads_per_slice(24);
    let mut det_ser = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(6)
        .with_max_discovery_quads_per_slice(24);
    let mut out_par = TrackedTagOutput::default();
    let mut out_ser = TrackedTagOutput::default();
    for f in 0..8 {
        let frame = if f < 6 { &uyvy_base } else { &cluttered_uyvy };
        let rp = det_par
            .apply_frame_into_with_executor(frame, &mut out_par, &exec2)
            .expect("2-core sliced discovery");
        let rs = det_ser
            .apply_frame_into(frame, &mut out_ser)
            .expect("1-core sliced discovery");
        assert_eq!(rp.discovery_slice, rs.discovery_slice);
        assert_eq!(out_par.validated.kept.items, out_ser.validated.kept.items);
    }
    let mut p_ids: Vec<u32> = out_par.validated.kept.items.iter().map(|d| d.id).collect();
    p_ids.sort_unstable();
    assert_eq!(p_ids, vec![1, 2, 3, 4, 5]);
}

#[test]
#[ignore = "100-frame BEFORE vs AFTER AVG/P50/P90/P99/MAX latency benchmark for discovery_slices"]
#[allow(clippy::print_stderr)]
fn bench_discovery_slices_100f_p50_p90_p99_max() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 960usize);
    let base_tags: Vec<(u32, usize, usize, usize)> = vec![
        (1, 120, 140, 8),
        (2, 480, 296, 10),
        (3, 860, 452, 12),
        (4, 240, 620, 10),
        (5, 820, 770, 12),
    ];
    let shift_tags = |tags: &[(u32, usize, usize, usize)],
                      dx: usize,
                      dy: usize|
     -> Vec<(u32, usize, usize, usize)> {
        tags.iter()
            .map(|&(id, x, y, c)| (id, x + dx, y + dy, c))
            .collect()
    };
    let tags_a0 = base_tags.clone();
    let tags_a1 = shift_tags(&base_tags, 2, 1);
    let mut tags_b0 = base_tags.clone();
    tags_b0.push((9, 600, 110, 10)); // new tag appears at frame 30
    let tags_b1 = shift_tags(&tags_b0, 2, 1);
    let tags_c0: Vec<_> = tags_b0
        .iter()
        .copied()
        .filter(|&(id, _, _, _)| id != 3)
        .collect(); // tag #3 disappears at frame 60
    let tags_c1 = shift_tags(&tags_c0, 2, 1);

    let make_uyvy = |tags: &[(u32, usize, usize, usize)]| {
        let r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, tags);
        pack_r8_to_direct_format(&r8, FourCc::UYVY).0
    };
    let make_bggr = |tags: &[(u32, usize, usize, usize)]| {
        multi_tag_bayer8_scene(
            FourCc::BGGR,
            ArucoDictionaryKind::AprilTag16h5,
            w,
            h,
            tags,
            false,
        )
    };

    let make_uyvy_cluttered = |tags: &[(u32, usize, usize, usize)]| {
        let mut r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, tags);
        {
            let mut w_view = r8.write().expect("writable");
            let plane = w_view.plane(0).expect("plane0");
            let stride = plane.stride;
            let data = plane.data;
            for gy in (24..h - 32).step_by(40) {
                for gx in (24..w - 32).step_by(40) {
                    let near_tag = tags.iter().any(|&(_, tx, ty, c)| {
                        let s = c * 6 + 24;
                        gx + 24 >= tx.saturating_sub(16)
                            && gx <= tx + s
                            && gy + 24 >= ty.saturating_sub(16)
                            && gy <= ty + s
                    });
                    if near_tag {
                        continue;
                    }
                    for dy in 0..20usize {
                        let row = (gy + dy) * stride;
                        for dx in 0..20usize {
                            let border = !(4..16).contains(&dy) || !(4..16).contains(&dx);
                            data[row + gx + dx] = if border { 24 } else { 225 };
                        }
                    }
                }
            }
        }
        pack_r8_to_direct_format(&r8, FourCc::UYVY).0
    };

    let uyvy_frames = [
        make_uyvy(&tags_a0),
        make_uyvy(&tags_a1),
        make_uyvy(&tags_b0),
        make_uyvy(&tags_b1),
        make_uyvy(&tags_c0),
        make_uyvy(&tags_c1),
    ];
    let bggr_frames = [
        make_bggr(&tags_a0),
        make_bggr(&tags_a1),
        make_bggr(&tags_b0),
        make_bggr(&tags_b1),
        make_bggr(&tags_c0),
        make_bggr(&tags_c1),
    ];
    let cluttered_uyvy_frames = [
        make_uyvy_cluttered(&tags_a0),
        make_uyvy_cluttered(&tags_a1),
        make_uyvy_cluttered(&tags_b0),
        make_uyvy_cluttered(&tags_b1),
        make_uyvy_cluttered(&tags_c0),
        make_uyvy_cluttered(&tags_c1),
    ];

    for (fmt_name, frames) in [
        ("1280x960 UYVY        ", &uyvy_frames),
        ("1280x960 BGGR8       ", &bggr_frames),
        ("1280x960 UYVY CLUTTER", &cluttered_uyvy_frames),
    ] {
        for (label, slices, full_every) in [
            ("BEFORE monolithic (every=50)", 0u8, 50u32),
            ("AFTER  discovery_slices=4   ", 4u8, 50u32),
            ("AFTER  discovery_slices=6   ", 6u8, 50u32),
            ("AFTER  discovery_slices=8   ", 8u8, 50u32),
        ] {
            let mut cfg = TrackedTagConfig::FAST_TRACK;
            cfg.tracking.full_search_every = full_every;
            cfg.tracking.discovery_slices = slices;
            cfg.tracking.max_discovery_quads_per_slice = 32;
            let mut det =
                TrackedTagDetector::new(TrackedTagStages::fast(dict), cfg).with_level_shift(2);
            let mut out = TrackedTagOutput::default();
            // Warm allocator once then reset cleanly so measurements exclude one-time buffer allocs.
            det.apply_frame_into(&frames[0], &mut out).expect("warm");
            det.reset();

            let mut times_us = Vec::with_capacity(100);
            let mut full_count = 0usize;
            let mut pickup_delay: Option<usize> = None;
            let mut steady_ok = 0usize;
            let mut steady_total = 0usize;

            for f in 0..100usize {
                let frame = if f < 30 {
                    &frames[f & 1]
                } else if f < 60 {
                    &frames[2 + (f & 1)]
                } else {
                    &frames[4 + (f & 1)]
                };
                let t0 = std::time::Instant::now();
                let rep = det.apply_frame_into(frame, &mut out).expect("frame");
                let us = t0.elapsed().as_secs_f64() * 1e6;
                times_us.push(us);
                if rep.plan.full_search.is_some() {
                    full_count += 1;
                }
                if (30..60).contains(&f)
                    && pickup_delay.is_none()
                    && out.validated.kept.items.iter().any(|d| d.id == 9)
                {
                    pickup_delay = Some(f - 30);
                }
                // Check recall on steady windows (after 1 sweep / after transition settles).
                let settle = usize::from(slices.max(1));
                if (settle..30).contains(&f) {
                    steady_total += 1;
                    if out.validated.kept.items.len() == 5 {
                        steady_ok += 1;
                    }
                } else if (30 + settle..60).contains(&f) && (slices >= 2 || f >= 50) {
                    steady_total += 1;
                    if out.validated.kept.items.len() == 6 {
                        steady_ok += 1;
                    }
                } else if (60 + 2..100).contains(&f) && (slices >= 2 || f >= 62) {
                    steady_total += 1;
                    if out.validated.kept.items.len() == 5 {
                        steady_ok += 1;
                    }
                }
            }
            let avg = times_us.iter().sum::<f64>() / times_us.len() as f64;
            times_us.sort_by(|a, b| a.total_cmp(b));
            let p50 = times_us[50];
            let p90 = times_us[90];
            let p99 = times_us[99];
            let max = *times_us.last().unwrap_or(&0.0);
            let pickup_str = pickup_delay
                .map(|d| format!("{d}f"))
                .unwrap_or_else(|| "missed".into());
            eprintln!(
                "{fmt_name} | {label} | AVG={avg:5.1} us | P50={p50:5.1} us | P90={p90:5.1} us | P99={p99:5.1} us | MAX={max:5.1} us | fulls={full_count} | pickup={pickup_str:>4} | recall={steady_ok}/{steady_total}"
            );
        }
    }
}

#[test]
#[ignore = "BEFORE vs AFTER AVG/P50/P90/P99/MAX benchmark for close 400px tag + 30-tag moving board on 1280x960 UYVY"]
#[allow(clippy::print_stderr)]
fn bench_close_large_tag_and_30tag_moving_board_uyvy() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let (w, h) = (1280usize, 960usize);

    // Scenario A: Huge close 400x400 px (cell=50) and 600x600 px (cell=75) tags on 1280x960 UYVY.
    for (tag_label, cell_px, tx, ty) in [
        (
            "Close 400x400px tag (1280x960 UYVY)",
            50usize,
            440usize,
            280usize,
        ),
        (
            "Close 600x600px tag (1280x960 UYVY)",
            75usize,
            340usize,
            180usize,
        ),
    ] {
        let r8 = multi_tag_scene(
            ArucoDictionaryKind::AprilTag36h11,
            w,
            h,
            &[(7, tx, ty, cell_px)],
        );
        let (uyvy, _) = pack_r8_to_direct_format(&r8, FourCc::UYVY);
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(24);
        let mut out = TrackedTagOutput::default();
        // Warm allocator once then reset cleanly.
        det.apply_frame_into(&uyvy, &mut out).expect("warm");
        det.reset();

        let mut times_us = Vec::with_capacity(60);
        let mut detected_frames = 0usize;
        let mut first_detect: Option<usize> = None;
        for f in 0..60usize {
            let t0 = std::time::Instant::now();
            det.apply_frame_into(&uyvy, &mut out).expect("close tag");
            times_us.push(t0.elapsed().as_secs_f64() * 1e6);
            if out.validated.kept.items.iter().any(|d| d.id == 7) {
                detected_frames += 1;
                if first_detect.is_none() {
                    first_detect = Some(f);
                }
            }
        }
        let avg = times_us.iter().sum::<f64>() / times_us.len() as f64;
        times_us.sort_by(|a, b| a.total_cmp(b));
        let p50 = times_us[30];
        let p90 = times_us[54];
        let p99 = times_us[59];
        let max = *times_us.last().unwrap_or(&0.0);
        eprintln!(
            "{tag_label} | slices=12 | AVG={avg:6.1} us | P50={p50:6.1} us | P90={p90:6.1} us | P99={p99:6.1} us | MAX={max:6.1} us | first={first_detect:?} | recall={detected_frames}/60"
        );
    }

    // Scenario B: 30-tag (6x5) moving calibration board on 1280x960 UYVY
    // Mix of smooth 3 px/frame drift, periodic 18 px fast jumps (misses direct relock),
    // and sudden stops!
    let make_board = |dx: usize, dy: usize| -> FrameLease {
        let mut tags = Vec::with_capacity(30);
        let mut id = 0u32;
        for row in 0..5usize {
            for col in 0..6usize {
                let x = 140 + col * 150 + dx;
                let y = 100 + row * 145 + dy;
                tags.push((id, x, y, 10usize)); // 80x80 px AprilTag 36h11
                id += 1;
            }
        }
        let r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag36h11, w, h, &tags);
        pack_r8_to_direct_format(&r8, FourCc::UYVY).0
    };
    let mut board_frames = Vec::with_capacity(20);
    // 0..10: smooth 3 px/frame motion; 10: sudden stop (same as 9); 11: big 22 px jump;
    // 12..15: smooth motion from jumped pos; 16: big -22 px jump back; 17..19: smooth.
    let offsets: [(usize, usize); 20] = [
        (0, 0),
        (3, 1),
        (6, 2),
        (9, 3),
        (12, 4),
        (15, 5),
        (18, 6),
        (21, 7),
        (24, 8),
        (27, 9),
        (27, 9),  // sudden stop
        (49, 25), // sudden 22x16 px jump -> misses direct relock!
        (52, 26),
        (55, 27),
        (58, 28),
        (61, 29),
        (35, 11), // sudden -26x-18 px jump -> misses direct relock!
        (38, 12),
        (41, 13),
        (44, 14),
    ];
    for &(dx, dy) in &offsets {
        board_frames.push(make_board(dx, dy));
    }

    for slices in [6u8, 12u8] {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(slices)
            .with_max_discovery_quads_per_slice(32);
        let mut out = TrackedTagOutput::default();
        // Warm allocator and acquire all 30 tags on frame 0..slices.
        for _ in 0..usize::from(slices) + 2 {
            det.apply_frame_into(&board_frames[0], &mut out)
                .expect("warm board");
        }
        // Run 100 frames (5 cycles of the 20-frame motion sequence).
        let mut times_us = Vec::with_capacity(100);
        let mut total_tags = 0usize;
        let mut recovery_frames = 0usize;
        let mut fallback_frames = 0usize;
        let mut stacked_fallback_and_slice = 0usize;
        let mut jump_times_us = Vec::new();
        for f in 0..100usize {
            let idx = f % board_frames.len();
            let t0 = std::time::Instant::now();
            let rep = det
                .apply_frame_into(&board_frames[idx], &mut out)
                .expect("board frame");
            let us = t0.elapsed().as_secs_f64() * 1e6;
            times_us.push(us);
            if idx == 11 || idx == 16 || idx == 0 {
                jump_times_us.push(us);
            }
            total_tags += out.validated.kept.items.len();
            if rep.recovery_pass {
                recovery_frames += 1;
            }
            if rep.rois > 0 {
                fallback_frames += 1;
            }
            if rep.rois > 0 && rep.discovery_slice.is_some() {
                stacked_fallback_and_slice += 1;
            }
        }
        let avg = times_us.iter().sum::<f64>() / times_us.len() as f64;
        times_us.sort_by(|a, b| a.total_cmp(b));
        let p50 = times_us[50];
        let p90 = times_us[90];
        let p99 = times_us[99];
        let max = *times_us.last().unwrap_or(&0.0);
        let jump_avg = jump_times_us.iter().sum::<f64>() / jump_times_us.len().max(1) as f64;
        eprintln!(
            "30-tag moving board (1280x960 UYVY) | slices={slices:2} | AVG={avg:6.1} us | P50={p50:6.1} us | P90={p90:6.1} us | P99={p99:6.1} us | MAX={max:6.1} us | jump_AVG={jump_avg:6.1} us | avg_tags={:.1}/30 | fb={fallback_frames} | rec={recovery_frames} | stacked_roi_slice={stacked_fallback_and_slice}",
            total_tags as f64 / 100.0
        );
    }
}

#[test]
fn close_large_tags_and_seam_sweep_1280x960_uyvy_recall() {
    let (w, h) = (1280usize, 960usize);
    let dict36 = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let dict16 = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;

    // 1. Close huge 400x400 px and 600x600 px tags on 1280x960 UYVY with
    //    discovery_slices(12) must detect on VERY FIRST FRAME (coarse slice 0)
    //    and maintain 100% lock on subsequent frames, with exact 2-core parity.
    for (dict, kind, cell_px, tx, ty) in [
        (
            dict36,
            ArucoDictionaryKind::AprilTag36h11,
            50usize,
            440,
            280,
        ), // 400x400 px
        (
            dict36,
            ArucoDictionaryKind::AprilTag36h11,
            75usize,
            340,
            180,
        ), // 600x600 px
        (dict16, ArucoDictionaryKind::AprilTag16h5, 68usize, 436, 276), // 408x408 px
    ] {
        let r8 = multi_tag_scene(kind, w, h, &[(7, tx, ty, cell_px)]);
        let (uyvy, _) = pack_r8_to_direct_format(&r8, FourCc::UYVY);
        let exec2 = TestScopedExecutor(&[1, 1]);
        let mut det_ser = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(24);
        let mut det_par = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(24);
        let mut out_ser = TrackedTagOutput::default();
        let mut out_par = TrackedTagOutput::default();

        for f in 0..14usize {
            let rs = det_ser.apply_frame_into(&uyvy, &mut out_ser).expect("ser");
            let rp = det_par
                .apply_frame_into_with_executor(&uyvy, &mut out_par, &exec2)
                .expect("par");
            assert!(rs.plan.full_search.is_none());
            assert_eq!(rs.discovery_slice, rp.discovery_slice);
            assert_eq!(
                out_ser.validated.kept.items.len(),
                1,
                "{kind:?} cell={cell_px} frame {f} must keep close tag locked"
            );
            assert_eq!(out_ser.validated.kept.items[0].id, 7);
            assert_eq!(out_ser.validated.kept.items, out_par.validated.kept.items);
        }
    }

    // 2. Full size sweep centered directly on an interior strip seam (y = 176
    //    for slices=12 -> 11 fine strips of base_h=88): proves ZERO dead zone
    //    between thin fine strips (slices 1..12) and coarse whole-frame slice 0.
    let seam_y = 176usize;
    for &(cell_px, side_px) in &[
        (4usize, 32usize),
        (6, 48),
        (7, 56),
        (8, 64),
        (9, 72),
        (10, 80),
        (12, 96),
        (16, 128),
        (25, 200),
        (50, 400),
    ] {
        let ty = seam_y.saturating_sub(side_px / 2).max(20);
        let r8 = multi_tag_scene(
            ArucoDictionaryKind::AprilTag36h11,
            w,
            h,
            &[(11, 500, ty, cell_px)],
        );
        let (uyvy, _) = pack_r8_to_direct_format(&r8, FourCc::UYVY);
        let mut det = TrackedTagDetector::new_fast_coarse(dict36)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(24);
        let mut out = TrackedTagOutput::default();
        let mut found = false;
        for _ in 0..12 {
            det.apply_frame_into(&uyvy, &mut out).expect("seam sweep");
            if out.validated.kept.items.iter().any(|d| d.id == 11) {
                found = true;
                break;
            }
        }
        assert!(
            found,
            "seam-centered {side_px}x{side_px} px (cell={cell_px}) 36h11 tag must be detected within 12 slices"
        );
    }
}

#[test]
fn moving_30tag_board_never_stacks_recovery_or_discovery_with_fallback() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let (w, h) = (1280usize, 960usize);
    let make_board = |dx: usize, dy: usize| -> FrameLease {
        let mut tags = Vec::with_capacity(30);
        let mut id = 0u32;
        for row in 0..5usize {
            for col in 0..6usize {
                tags.push((id, 140 + col * 150 + dx, 100 + row * 145 + dy, 10usize));
                id += 1;
            }
        }
        let r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag36h11, w, h, &tags);
        pack_r8_to_direct_format(&r8, FourCc::UYVY).0
    };
    let frames: Vec<FrameLease> = [
        (0, 0),
        (3, 1),
        (6, 2),
        (9, 3),
        (9, 3),   // sudden stop
        (31, 19), // sudden fast jump -> misses direct relock!
        (34, 20),
        (37, 21),
    ]
    .iter()
    .map(|&(dx, dy)| make_board(dx, dy))
    .collect();

    for slices in [6u8, 12u8] {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(slices)
            .with_max_discovery_quads_per_slice(32);
        let mut out = TrackedTagOutput::default();
        for _ in 0..usize::from(slices) + 1 {
            det.apply_frame_into(&frames[0], &mut out).expect("acquire");
        }
        assert_eq!(out.validated.kept.items.len(), 30, "acquired all 30 tags");

        for (step, frame) in frames.iter().enumerate() {
            let rep = det.apply_frame_into(frame, &mut out).expect("move");
            assert!(
                !rep.recovery_pass,
                "slices={slices} step={step}: recovery_pass must never stack with discovery_slices"
            );
            assert!(
                !(rep.rois > 0 && rep.discovery_slice.is_some()),
                "slices={slices} step={step}: discovery_slice must never stack on a direct_relock fallback frame"
            );
            assert_eq!(
                out.validated.kept.items.len(),
                30,
                "slices={slices} step={step}: all 30 moving tags must remain recalled"
            );
        }
    }
}

#[test]
fn noisy_gain15x_stationary_280px_board_50_frames_zero_corner_drift() {
    use eidos_aruco::PointF;
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 960usize);
    // 4 stationary 288x288 px (6 cells * 48 px) AprilTag 16h5 tags on 1280x960 UYVY
    // simulating a close calibration target at gain=15x (sigma=8 luma noise per frame).
    let cell = 48usize;
    let side = (cell * 6) as f32;
    let layout: [(u32, usize, usize); 4] = [
        (12, 220, 120),
        (13, 740, 120),
        (17, 220, 540),
        (18, 740, 540),
    ];
    let tags: Vec<(u32, usize, usize, usize)> =
        layout.iter().map(|&(id, x, y)| (id, x, y, cell)).collect();
    let clean_r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &tags);
    let clean_bytes = clean_r8.to_visible_vec().expect("clean r8");

    let mut det = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(12)
        .with_max_discovery_quads_per_slice(24);
    let mut out = TrackedTagOutput::default();

    let mut max_corner_err = 0.0f32;
    let mut max_side_skew = 0.0f32;

    // Deterministic Xorshift64 + triangular/sum-of-4-uniforms (sigma ~= 8.0 luma)
    // so every frame has independent high-gain sensor noise.
    let mut rng = 0x9E37_79B9_7F4A_7C15u64;
    let mut noisy_r8 = vec![0u8; w * h];
    for f in 0..50usize {
        for (dst, &src) in noisy_r8.iter_mut().zip(&clean_bytes) {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            // Sum of 4 independent bytes in [0..16] minus 32 -> zero-mean noise with sigma ~= 9.2 luma.
            let n = ((rng & 0xF) as i32)
                + (((rng >> 4) & 0xF) as i32)
                + (((rng >> 8) & 0xF) as i32)
                + (((rng >> 12) & 0xF) as i32)
                - 30;
            *dst = (i32::from(src) + n).clamp(0, 255) as u8;
        }
        let r8_frame =
            eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &noisy_r8).expect("r8");
        let (uyvy, _) = pack_r8_to_direct_format(&r8_frame, FourCc::UYVY);
        det.apply_frame_into(&uyvy, &mut out).expect("noisy frame");

        assert_eq!(
            out.validated.kept.items.len(),
            4,
            "frame {f}: all 4 noisy 288px tags must stay locked"
        );
        for (det_item, quad) in out.validated.kept.items.iter().zip(&out.refined.items) {
            let &(_, tx, ty) = layout
                .iter()
                .find(|&&(id, _, _)| id == det_item.id)
                .expect("known id");
            let truth = [
                PointF {
                    x: tx as f32 - 0.5,
                    y: ty as f32 - 0.5,
                },
                PointF {
                    x: tx as f32 + side - 0.5,
                    y: ty as f32 - 0.5,
                },
                PointF {
                    x: tx as f32 + side - 0.5,
                    y: ty as f32 + side - 0.5,
                },
                PointF {
                    x: tx as f32 - 0.5,
                    y: ty as f32 + side - 0.5,
                },
            ];
            let mut min_s = f32::MAX;
            let mut max_s = 0.0f32;
            for k in 0..4 {
                let c = quad.corners[k];
                let d = ((c.x - truth[k].x).powi(2) + (c.y - truth[k].y).powi(2)).sqrt();
                max_corner_err = max_corner_err.max(d);
                assert!(
                    d < 1.5,
                    "frame {f} id={} corner {k} drifted {d:.2} px (got {c:?}, truth {:?})",
                    det_item.id,
                    truth[k]
                );
                let next = quad.corners[(k + 1) & 3];
                let s = ((next.x - c.x).powi(2) + (next.y - c.y).powi(2)).sqrt();
                min_s = min_s.min(s);
                max_s = max_s.max(s);
            }
            let skew = max_s - min_s;
            max_side_skew = max_side_skew.max(skew);
            assert!(
                skew < 3.0,
                "frame {f} id={} side skew {skew:.2} px (min={min_s:.1}, max={max_s:.1})",
                det_item.id
            );
        }
    }
    assert!(max_corner_err < 1.5);
    assert!(max_side_skew < 3.0);
}

#[test]
#[ignore = "BEFORE vs AFTER AVG/P50/P90/P99/MAX benchmark for 6-tag stationary, 28-tag close-up stationary, and 28-tag close-up moving on 1280x960 UYVY"]
#[allow(clippy::print_stderr)]
fn bench_psram_6tag_and_28tag_1280x960_uyvy() {
    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 960usize);

    // 1. 6-tag stationary (1280x960 UYVY, 96x96 px AprilTag 16h5)
    let tags_6: Vec<(u32, usize, usize, usize)> = vec![
        (1, 120, 120, 16),
        (2, 540, 120, 16),
        (3, 960, 120, 16),
        (4, 120, 560, 16),
        (5, 540, 560, 16),
        (6, 960, 560, 16),
    ];
    let r8_6 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &tags_6);
    let (uyvy_6, _) = pack_r8_to_direct_format(&r8_6, FourCc::UYVY);

    // 2 & 3. 28-tag (7x4) close-up board (1280x960 UYVY, 108x108 px tags on 160x185 px pitch)
    let make_28_board = |dx: usize, dy: usize| -> FrameLease {
        let mut tags = Vec::with_capacity(28);
        let mut id = 0u32;
        for row in 0..4usize {
            for col in 0..7usize {
                let x = 70 + col * 155 + dx;
                let y = 80 + row * 190 + dy;
                tags.push((id, x, y, 18usize)); // 108x108 px AprilTag 16h5
                id += 1;
            }
        }
        let r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &tags);
        pack_r8_to_direct_format(&r8, FourCc::UYVY).0
    };
    let uyvy_28_stat = make_28_board(0, 0);
    let offsets_28: [(usize, usize); 20] = [
        (0, 0),
        (3, 1),
        (6, 2),
        (9, 3),
        (12, 4),
        (15, 5),
        (18, 6),
        (21, 7),
        (24, 8),
        (27, 9),
        (27, 9),  // sudden stop
        (52, 27), // fast jump -> misses direct relock
        (55, 28),
        (58, 29),
        (61, 30),
        (64, 31),
        (36, 12), // fast reverse jump -> misses direct relock
        (39, 13),
        (42, 14),
        (45, 15),
    ];
    let frames_28_move: Vec<FrameLease> = offsets_28
        .iter()
        .map(|&(dx, dy)| make_28_board(dx, dy))
        .collect();

    let run_scenario = |label: &str, frames: &[FrameLease], expected: usize| {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(24);
        let mut out = TrackedTagOutput::default();
        // Acquire all tags + warm allocator.
        for _ in 0..14 {
            det.apply_frame_into(&frames[0], &mut out).expect("warm");
        }
        let mut times_us = Vec::with_capacity(100);
        let mut total_tags = 0usize;
        let mut total_level_px = 0u64;
        let mut slice_frames = 0usize;
        let mut fb_frames = 0usize;
        for f in 0..100usize {
            let frame = &frames[f % frames.len()];
            let t0 = std::time::Instant::now();
            let rep = det.apply_frame_into(frame, &mut out).expect("frame");
            times_us.push(t0.elapsed().as_secs_f64() * 1e6);
            total_tags += out.validated.kept.items.len();
            total_level_px += rep.level_pixels;
            if rep.discovery_slice.is_some() {
                slice_frames += 1;
            }
            if rep.rois > 0 {
                fb_frames += 1;
            }
        }
        let avg = times_us.iter().sum::<f64>() / times_us.len() as f64;
        times_us.sort_by(|a, b| a.total_cmp(b));
        let p50 = times_us[50];
        let p90 = times_us[90];
        let p99 = times_us[99];
        let max = *times_us.last().unwrap_or(&0.0);
        eprintln!(
            "{label:<36} | AVG={avg:6.1} us | P50={p50:6.1} us | P90={p90:6.1} us | P99={p99:6.1} us | MAX={max:6.1} us | tags={:.1}/{expected} | avg_lvl_px={:6.0} | slices={slice_frames} | fb={fb_frames}",
            total_tags as f64 / 100.0,
            total_level_px as f64 / 100.0
        );
    };

    run_scenario("6-tag  stationary (1280x960 UYVY)", &[uyvy_6], 6);
    run_scenario("28-tag stationary (1280x960 UYVY)", &[uyvy_28_stat], 28);
    run_scenario("28-tag moving     (1280x960 UYVY)", &frames_28_move, 28);
}

#[test]
fn overlapped_dual_core_relock_discovery_matches_single_core_and_reduces_barriers() {
    use core::sync::atomic::{AtomicUsize, Ordering};

    struct CountingExecutor<'a, E> {
        inner: &'a E,
        calls: AtomicUsize,
    }
    impl<E: eidos_core::BandExecutor> eidos_core::BandExecutor for CountingExecutor<'_, E> {
        fn worker_count(&self) -> usize {
            self.inner.worker_count()
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.calls.fetch_add(1, Ordering::Relaxed);
            self.inner.run_bands(total_rows, f);
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.calls.fetch_add(1, Ordering::Relaxed);
            self.inner.run_bands_mut(total_rows, dst_stride, dst, f);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 960usize);
    let base_tags: Vec<(u32, usize, usize, usize)> = vec![
        (3, 120, 120, 16),
        (5, 540, 120, 16),
        (6, 960, 120, 16),
        (7, 120, 520, 16),
        (8, 540, 520, 16),
        (20, 960, 520, 16),
    ];
    let mut with_new = base_tags.clone();
    with_new.push((14, 340, 320, 16));
    let r8_base = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &base_tags);
    let r8_new = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &with_new);
    let uyvy_base = pack_r8_to_direct_format(&r8_base, FourCc::UYVY).0;
    let uyvy_new = pack_r8_to_direct_format(&r8_new, FourCc::UYVY).0;

    let exec_raw = eidos_core::ScopedThreadExecutor::symmetric(2);
    let exec = CountingExecutor {
        inner: &exec_raw,
        calls: AtomicUsize::new(0),
    };

    let mut det_1c = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(12)
        .with_max_discovery_quads_per_slice(16);
    let mut det_2c = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(12)
        .with_max_discovery_quads_per_slice(16);
    let mut out_1c = TrackedTagOutput::default();
    let mut out_2c = TrackedTagOutput::default();

    // Warm through 12 slices to lock all 6 base tags.
    for _ in 0..14 {
        det_1c
            .apply_frame_into(&uyvy_base, &mut out_1c)
            .expect("1c warm");
        det_2c
            .apply_frame_into_with_executor(&uyvy_base, &mut out_2c, &exec)
            .expect("2c warm");
    }

    // Steady-state 12-frame sweep: overlapped dual-core must use exactly 1
    // `run_bands` barrier per clean frame (vs 3–4 before) and match 1-core IDs.
    exec.calls.store(0, Ordering::Relaxed);
    for _ in 0..12 {
        let rep_1c = det_1c
            .apply_frame_into(&uyvy_base, &mut out_1c)
            .expect("1c");
        let rep_2c = det_2c
            .apply_frame_into_with_executor(&uyvy_base, &mut out_2c, &exec)
            .expect("2c");
        assert_eq!(rep_1c.discovery_slice, rep_2c.discovery_slice);
        let mut ids_1: Vec<u32> = out_1c.validated.kept.items.iter().map(|d| d.id).collect();
        let mut ids_2: Vec<u32> = out_2c.validated.kept.items.iter().map(|d| d.id).collect();
        ids_1.sort_unstable();
        ids_2.sort_unstable();
        assert_eq!(ids_1, vec![3, 5, 6, 7, 8, 20]);
        assert_eq!(ids_1, ids_2);
    }
    let steady_barriers = exec.calls.load(Ordering::Relaxed);
    assert_eq!(
        steady_barriers, 12,
        "expected exactly 1 overlapped run_bands barrier per clean frame (got {steady_barriers} across 12 frames)"
    );

    // New tag #14 enters the scene: overlapped dual-core must discover it within <= 12 slices.
    let mut found_14 = false;
    for _ in 0..12 {
        det_2c
            .apply_frame_into_with_executor(&uyvy_new, &mut out_2c, &exec)
            .expect("2c new");
        if out_2c.validated.kept.items.iter().any(|d| d.id == 14) {
            found_14 = true;
        }
    }
    assert!(
        found_14,
        "overlapped dual-core discovery must acquire newly appearing tag #14"
    );
}

#[test]
#[ignore = "2-core UYVY 1280x960 & 1280x720 det_max benchmark (6-tag clean/cluttered, 30-tag, slice 0 vs 1..11)"]
#[allow(clippy::print_stderr, unsafe_code)]
fn bench_2core_uyvy_det_max_1280x960_and_1280x720() {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};

    // Persistent 2-worker BandExecutor (no per-call OS thread spawn overhead,
    // mirroring a bare-metal dual-core MCU mailbox wakeup).
    struct Persistent2CoreExecutor {
        state: Arc<(Mutex<PoolState>, Condvar)>,
        barriers: AtomicUsize,
        _worker: std::thread::JoinHandle<()>,
    }
    type PoolTask = (*const (), unsafe fn(*const ()));
    struct PoolState {
        epoch: u64,
        done_epoch: u64,
        shutdown: bool,
        task: Option<PoolTask>,
    }
    unsafe impl Send for PoolState {}
    impl Persistent2CoreExecutor {
        fn new() -> Self {
            let state = Arc::new((
                Mutex::new(PoolState {
                    epoch: 0,
                    done_epoch: 0,
                    shutdown: false,
                    task: None,
                }),
                Condvar::new(),
            ));
            let s2 = Arc::clone(&state);
            let worker = std::thread::spawn(move || {
                let (lock, cvar) = &*s2;
                let mut seen = 0u64;
                loop {
                    let job = {
                        let mut g = lock.lock().unwrap();
                        while g.epoch == seen && !g.shutdown {
                            g = cvar.wait(g).unwrap();
                        }
                        if g.shutdown {
                            break;
                        }
                        seen = g.epoch;
                        g.task.take()
                    };
                    if let Some((ptr, f)) = job {
                        unsafe { f(ptr) };
                    }
                    let mut g = lock.lock().unwrap();
                    g.done_epoch = seen;
                    cvar.notify_one();
                }
            });
            Self {
                state,
                barriers: AtomicUsize::new(0),
                _worker: worker,
            }
        }
    }
    impl Drop for Persistent2CoreExecutor {
        fn drop(&mut self) {
            let (lock, cvar) = &*self.state;
            let mut g = lock.lock().unwrap();
            g.shutdown = true;
            cvar.notify_all();
        }
    }
    impl eidos_core::BandExecutor for Persistent2CoreExecutor {
        fn worker_count(&self) -> usize {
            2
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            if total_rows == 1 {
                f(0, 0..1);
                return;
            }
            let mid = total_rows / 2;
            let ctx = (&f, mid..total_rows);
            unsafe fn run_one<F: Fn(usize, core::ops::Range<usize>) + Sync>(ptr: *const ()) {
                let (f, range) = unsafe { &*(ptr as *const (&F, core::ops::Range<usize>)) };
                f(1, range.clone());
            }
            let (lock, cvar) = &*self.state;
            let my_epoch = {
                let mut g = lock.lock().unwrap();
                g.epoch += 1;
                g.task = Some((core::ptr::from_ref(&ctx).cast(), run_one::<F>));
                cvar.notify_one();
                g.epoch
            };
            f(0, 0..mid);
            let mut g = lock.lock().unwrap();
            while g.done_epoch < my_epoch {
                g = cvar.wait(g).unwrap();
            }
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let exec2 = Persistent2CoreExecutor::new();

    let add_clutter = |base: &FrameLease,
                       w: usize,
                       h: usize,
                       tags: &[(u32, usize, usize, usize)]|
     -> FrameLease {
        let mut buf = base.planes()[0].data().to_vec();
        let draw_rect = |pixels: &mut [u8], x0: usize, y0: usize, rw: usize, rh: usize, v: u8| {
            for y in y0..(y0 + rh).min(h) {
                let row = y * w;
                for x in x0..(x0 + rw).min(w) {
                    pixels[row + x] = v;
                }
            }
        };
        for i in 0..36usize {
            let cx = 40 + (i * 197) % (w - 140);
            let cy = 24 + (i * 131) % (h - 90);
            let rw = 36 + (i * 17) % 48;
            let rh = 32 + (i * 23) % 44;
            let near_tag = tags.iter().any(|&(_, tx, ty, cell)| {
                let side = cell * 6 + 20;
                cx + rw + 16 > tx && cx < tx + side && cy + rh + 16 > ty && cy < ty + side
            });
            if near_tag {
                continue;
            }
            draw_rect(&mut buf, cx, cy, rw, rh, 24);
            draw_rect(
                &mut buf,
                cx + 6,
                cy + 6,
                rw.saturating_sub(12),
                rh.saturating_sub(12),
                215,
            );
            draw_rect(&mut buf, cx + 10, cy + rh / 2, rw.saturating_sub(20), 4, 30);
        }
        eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &buf).expect("clutter r8")
    };

    let tags_6_960: Vec<(u32, usize, usize, usize)> = vec![
        (3, 120, 120, 16),
        (5, 540, 120, 16),
        (6, 960, 120, 16),
        (7, 120, 520, 16),
        (8, 540, 520, 16),
        (20, 960, 520, 16),
    ];
    let r8_6_960 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 960, &tags_6_960);
    let uyvy_6_960_clean = pack_r8_to_direct_format(&r8_6_960, FourCc::UYVY).0;
    let uyvy_6_960_clutter = pack_r8_to_direct_format(
        &add_clutter(&r8_6_960, 1280, 960, &tags_6_960),
        FourCc::UYVY,
    )
    .0;

    let tags_6_720: Vec<(u32, usize, usize, usize)> = vec![
        (3, 120, 80, 16),
        (5, 540, 80, 16),
        (6, 960, 80, 16),
        (7, 120, 420, 16),
        (8, 540, 420, 16),
        (20, 960, 420, 16),
    ];
    let r8_6_720 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags_6_720);
    let uyvy_6_720_clutter = pack_r8_to_direct_format(
        &add_clutter(&r8_6_720, 1280, 720, &tags_6_720),
        FourCc::UYVY,
    )
    .0;

    let mut tags_30 = Vec::with_capacity(30);
    let mut id = 0u32;
    for row in 0..5usize {
        for col in 0..6usize {
            tags_30.push((id, 70 + col * 190, 50 + row * 175, 16usize));
            id += 1;
        }
    }
    let r8_30_960 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 960, &tags_30);
    let uyvy_30_960 = pack_r8_to_direct_format(&r8_30_960, FourCc::UYVY).0;

    let stats = |v: &mut Vec<f64>| -> (f64, f64, f64, f64, f64) {
        if v.is_empty() {
            return (0.0, 0.0, 0.0, 0.0, 0.0);
        }
        let avg = v.iter().sum::<f64>() / v.len() as f64;
        v.sort_by(|a, b| a.total_cmp(b));
        let n = v.len();
        (
            avg,
            v[n / 2],
            v[(n * 90) / 100],
            v[(n * 99) / 100],
            v[n - 1],
        )
    };

    let run_case = |label: &str, frame: &FrameLease, expected: usize, two_core: bool| {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(16);
        let mut out = TrackedTagOutput::default();
        for _ in 0..16 {
            if two_core {
                det.apply_frame_into_with_executor(frame, &mut out, &exec2)
                    .expect("warm");
            } else {
                det.apply_frame_into(frame, &mut out).expect("warm");
            }
        }
        exec2.barriers.store(0, Ordering::Relaxed);
        let mut all_us = Vec::with_capacity(120);
        let mut s0_us = Vec::new();
        let mut s1_11_us = Vec::new();
        let mut total_tags = 0usize;
        for _ in 0..120usize {
            let t0 = std::time::Instant::now();
            let rep = if two_core {
                det.apply_frame_into_with_executor(frame, &mut out, &exec2)
                    .expect("frame")
            } else {
                det.apply_frame_into(frame, &mut out).expect("frame")
            };
            let us = t0.elapsed().as_secs_f64() * 1e6;
            all_us.push(us);
            total_tags += out.validated.kept.items.len();
            match rep.discovery_slice {
                Some(0) => s0_us.push(us),
                Some(_) => s1_11_us.push(us),
                None => {}
            }
        }
        let barriers_per_frame = if two_core {
            exec2.barriers.load(Ordering::Relaxed) as f64 / 120.0
        } else {
            0.0
        };
        let (avg, p50, p90, p99, max) = stats(&mut all_us);
        let (s0_avg, s0_p50, _, _, s0_max) = stats(&mut s0_us);
        let (s1_avg, s1_p50, _, _, s1_max) = stats(&mut s1_11_us);
        eprintln!(
            "{label:<36} | AVG={avg:6.1} | P50={p50:6.1} | P90={p90:6.1} | P99={p99:6.1} | MAX={max:6.1} us | tags={:.1}/{expected} | bar/f={barriers_per_frame:.2} | s0={s0_avg:5.1}/{s0_p50:5.1}/{s0_max:5.1} | s1..11={s1_avg:5.1}/{s1_p50:5.1}/{s1_max:5.1}",
            total_tags as f64 / 120.0,
        );
    };

    run_case(
        "1c 6-tag clean   1280x960 UYVY",
        &uyvy_6_960_clean,
        6,
        false,
    );
    run_case("2c 6-tag clean   1280x960 UYVY", &uyvy_6_960_clean, 6, true);
    run_case(
        "1c 6-tag clutter 1280x960 UYVY",
        &uyvy_6_960_clutter,
        6,
        false,
    );
    run_case(
        "2c 6-tag clutter 1280x960 UYVY",
        &uyvy_6_960_clutter,
        6,
        true,
    );
    run_case(
        "2c 6-tag clutter 1280x720 UYVY",
        &uyvy_6_720_clutter,
        6,
        true,
    );
    run_case("1c 30-tag board  1280x960 UYVY", &uyvy_30_960, 30, false);
    run_case("2c 30-tag board  1280x960 UYVY", &uyvy_30_960, 30, true);
}

#[test]
fn border_tag_at_frame_edge_stays_locked_on_direct_relock_pass1() {
    use core::sync::atomic::{AtomicUsize, Ordering};

    struct Counting2CoreExecutor(AtomicUsize);
    impl eidos_core::BandExecutor for Counting2CoreExecutor {
        fn worker_count(&self) -> usize {
            2
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.0.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let mid = total_rows / 2;
            if mid == 0 {
                f(0, 0..total_rows);
                return;
            }
            std::thread::scope(|s| {
                let h = s.spawn(|| f(1, mid..total_rows));
                f(0, 0..mid);
                h.join().expect("worker 1");
            });
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.0.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    // 16h5 has 6x6 cells (border + 4x4 payload). With cell=8, side=48 px:
    // - x0=1230 -> occupies x=1230..1278 (1 px right quiet zone)
    // - x0=1232 -> occupies x=1232..1280 (flush against right edge x=1279, 0 px quiet zone)
    let interior_5: [(u32, usize, usize, usize); 5] = [
        (3, 120, 80, 12),
        (5, 480, 80, 12),
        (6, 840, 80, 12),
        (7, 240, 420, 12),
        (8, 680, 420, 12),
    ];
    let mut tags_1px = interior_5.to_vec();
    tags_1px.push((20, 1230, 320, 8));
    let mut tags_flush = interior_5.to_vec();
    tags_flush.push((20, 1232, 320, 8));

    let uyvy_1px = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags_1px),
        FourCc::UYVY,
    )
    .0;
    let uyvy_flush = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags_flush),
        FourCc::UYVY,
    )
    .0;
    let uyvy_occluded = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &interior_5),
        FourCc::UYVY,
    )
    .0;

    let exec = Counting2CoreExecutor(AtomicUsize::new(0));
    let mut det = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(12)
        .with_max_discovery_quads_per_slice(16);
    let mut out = TrackedTagOutput::default();

    // Acquire all 6 tags across 12 discovery slices on the 1 px border scene.
    for _ in 0..14 {
        det.apply_frame_into_with_executor(&uyvy_1px, &mut out, &exec)
            .expect("acquire 1px border");
    }
    assert_eq!(out.validated.kept.items.len(), 6, "all 6 tags acquired");
    assert!(
        out.validated.kept.items.iter().any(|d| d.id == 20),
        "border tag 20 acquired"
    );

    // Steady-state 1 px right-border tag must stay 100% locked on Pass 1 with
    // 0 fallback ROIs, active discovery slice, and 1 barrier per frame.
    exec.0.store(0, Ordering::Relaxed);
    for f in 0..12 {
        let rep = det
            .apply_frame_into_with_executor(&uyvy_1px, &mut out, &exec)
            .expect("steady 1px border");
        assert_eq!(
            rep.direct_relock_hits, 6,
            "frame {f}: border tag 20 dropped from direct_relock Pass 1"
        );
        assert_eq!(rep.rois, 0, "frame {f}: unexpected fallback ROI");
        assert!(
            rep.discovery_slice.is_some(),
            "frame {f}: discovery slice should stay active"
        );
    }
    assert_eq!(
        exec.0.load(Ordering::Relaxed),
        12,
        "12 steady frames should use 1 barrier/frame"
    );

    // Slide Tag 20 flush to x=1279 (0 px right quiet zone): must stay locked
    // on Pass 1 via zero-error border relock with zero fallback ROIs.
    let rep_slide = det
        .apply_frame_into_with_executor(&uyvy_flush, &mut out, &exec)
        .expect("slide to flush");
    assert_eq!(out.validated.kept.items.len(), 6);
    assert!(out.validated.kept.items.iter().any(|d| d.id == 20));
    let _ = rep_slide;
    exec.0.store(0, Ordering::Relaxed);
    for f in 0..10 {
        let rep = det
            .apply_frame_into_with_executor(&uyvy_flush, &mut out, &exec)
            .expect("steady flush border");
        assert_eq!(
            rep.direct_relock_hits, 6,
            "flush frame {f}: clipped border tag 20 must stay locked on Pass 1"
        );
        assert_eq!(rep.rois, 0, "flush frame {f}: unexpected fallback ROI");
        assert!(rep.discovery_slice.is_some());
    }
    assert_eq!(
        exec.0.load(Ordering::Relaxed),
        10,
        "10 flush border frames should use 1 barrier/frame"
    );

    // Zero hallucination: when the flush border tag is occluded, Pass 1 must
    // immediately reject ID 20 and keep the other 5 locked.
    let rep_occ = det
        .apply_frame_into_with_executor(&uyvy_occluded, &mut out, &exec)
        .expect("occluded flush border");
    assert_eq!(rep_occ.direct_relock_hits, 5);
    assert_eq!(out.validated.kept.items.len(), 5);
    assert!(
        out.validated.kept.items.iter().all(|d| d.id != 20),
        "must not hallucinate occluded border tag 20"
    );
}

#[test]
fn overlapped_dual_core_commits_speculative_slice_on_first_miss_and_overlaps_fallback_roi() {
    use core::sync::atomic::{AtomicUsize, Ordering};

    struct Counting2CoreExecutor(AtomicUsize);
    impl eidos_core::BandExecutor for Counting2CoreExecutor {
        fn worker_count(&self) -> usize {
            2
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.0.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let mid = total_rows / 2;
            if mid == 0 {
                f(0, 0..total_rows);
                return;
            }
            std::thread::scope(|s| {
                let h = s.spawn(|| f(1, mid..total_rows));
                f(0, 0..mid);
                h.join().expect("worker 1");
            });
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.0.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let base_5: [(u32, usize, usize, usize); 5] = [
        (3, 120, 80, 12),
        (5, 480, 80, 12),
        (6, 840, 80, 12),
        (7, 240, 420, 12),
        (8, 680, 420, 12),
    ];
    let make_uyvy = |extra: Option<(u32, usize, usize, usize)>| {
        let mut tags = base_5.to_vec();
        if let Some(t) = extra {
            tags.push(t);
        }
        pack_r8_to_direct_format(
            &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags),
            FourCc::UYVY,
        )
        .0
    };
    let f_base = make_uyvy(Some((20, 1000, 360, 14)));
    let f_occluded = make_uyvy(None);
    // Orthogonal 22 px steps (> max_corner_jump=18 px, well inside fallback ROI)
    let f_jump_a = make_uyvy(Some((20, 1022, 360, 14)));
    let f_jump_b = make_uyvy(Some((20, 1022, 382, 14)));

    let exec = Counting2CoreExecutor(AtomicUsize::new(0));
    let mut det = TrackedTagDetector::new_fast_coarse(dict)
        .with_discovery_slices(12)
        .with_max_discovery_quads_per_slice(16);
    let mut out = TrackedTagOutput::default();

    // Acquire all 6 tags cleanly.
    for _ in 0..14 {
        det.apply_frame_into_with_executor(&f_base, &mut out, &exec)
            .expect("acquire");
    }
    let pre = det
        .apply_frame_into_with_executor(&f_base, &mut out, &exec)
        .expect("steady pre");
    assert_eq!(pre.direct_relock_hits, 6);
    assert_eq!(pre.rois, 0);
    let expected_next_slice = (pre.discovery_slice.expect("steady slice") + 1) % 12;

    // --- Subtest A: 1-tag unexpected occlusion ---
    // Frame 0 (first unexpected miss): Fix A must NOT discard Core 1's
    // speculative discovery slice — it commits `expected_next_slice`!
    let rep_miss0 = det
        .apply_frame_into_with_executor(&f_occluded, &mut out, &exec)
        .expect("occ miss 0");
    assert_eq!(rep_miss0.direct_relock_hits, 5);
    assert_eq!(rep_miss0.rois, 1);
    assert_eq!(
        rep_miss0.discovery_slice,
        Some(expected_next_slice),
        "Fix A: first unexpected 1-tag miss must commit speculative discovery slice"
    );
    assert_eq!(out.validated.kept.items.len(), 5);

    // Frames 1..3 while occluded (`track.missed > 0`): Fix B skips speculative
    // discovery and overlaps `Core 0: 5-tag relock || Core 1: 1-ROI fallback`
    // in ONE barrier per frame!
    exec.0.store(0, Ordering::Relaxed);
    for k in 0..3 {
        let rep = det
            .apply_frame_into_with_executor(&f_occluded, &mut out, &exec)
            .expect("occ steady");
        assert_eq!(rep.direct_relock_hits, 5, "occ frame {k}");
        assert_eq!(rep.rois, 1, "occ frame {k}");
        assert_eq!(
            rep.discovery_slice, None,
            "Fix B: occ frame {k} should skip speculative discovery"
        );
    }
    assert_eq!(
        exec.0.load(Ordering::Relaxed),
        3,
        "Fix B: 3 occluded frames must run in 1.00 barrier/frame"
    );

    // Tag 20 reappears -> Worker 1 fallback ROI recovers it; next frame returns
    // cleanly to `direct_relock || discovery_slice` at 1 barrier/frame.
    let rep_reappear = det
        .apply_frame_into_with_executor(&f_base, &mut out, &exec)
        .expect("reappear");
    assert_eq!(rep_reappear.direct_relock_hits, 5);
    assert_eq!(out.validated.kept.items.len(), 6);
    assert!(out.validated.kept.items.iter().any(|d| d.id == 20));

    exec.0.store(0, Ordering::Relaxed);
    let rep_back = det
        .apply_frame_into_with_executor(&f_base, &mut out, &exec)
        .expect("back steady");
    assert_eq!(rep_back.direct_relock_hits, 6);
    assert_eq!(rep_back.rois, 0);
    assert_eq!(
        rep_back.discovery_slice,
        Some((expected_next_slice + 1) % 12),
        "discovery_slice_idx must continue cleanly after committed first-miss slice"
    );
    assert_eq!(exec.0.load(Ordering::Relaxed), 1);

    // --- Subtest B: Repeat-miss flickering/jumping tag while `track.missed == 0` ---
    // Jump 1 (unexpected Pass 1 miss -> recovered by fallback ROI, so `missed == 0`,
    // AND recorded in `relock_prev_missed_ids`; Fix A commits speculative slice!).
    let rep_j1 = det
        .apply_frame_into_with_executor(&f_jump_a, &mut out, &exec)
        .expect("jump 1");
    assert_eq!(rep_j1.direct_relock_hits, 5);
    assert_eq!(rep_j1.rois, 1);
    assert!(rep_j1.discovery_slice.is_some());
    assert_eq!(out.validated.kept.items.len(), 6);

    // Jump 2 (still `missed == 0`, but in `relock_prev_missed_ids`!): Fix B
    // routes directly to overlapped `relock || fallback_roi` (skipping
    // speculative discovery!) and recovers all 6 tags.
    let rep_j2 = det
        .apply_frame_into_with_executor(&f_jump_b, &mut out, &exec)
        .expect("jump 2");
    assert_eq!(rep_j2.direct_relock_hits, 5);
    assert_eq!(rep_j2.rois, 1);
    assert_eq!(
        rep_j2.discovery_slice, None,
        "Fix B: repeat-miss tag must skip speculative discovery and overlap relock || fallback"
    );
    assert_eq!(out.validated.kept.items.len(), 6);

    // Sudden stop at `f_jump_b`: Worker 1's parallel fallback ROI catches the
    // stopped tag (zeroing velocity), then on the very next stationary frame
    // Worker 0's free health probe relocks all 6 tags and clears
    // `relock_prev_missed_ids`.
    let _rep_stop = det
        .apply_frame_into_with_executor(&f_jump_b, &mut out, &exec)
        .expect("sudden stop");
    assert_eq!(out.validated.kept.items.len(), 6);
    let rep_stab = det
        .apply_frame_into_with_executor(&f_jump_b, &mut out, &exec)
        .expect("stabilize");
    assert_eq!(rep_stab.direct_relock_hits, 6);
    assert_eq!(out.validated.kept.items.len(), 6);

    // Next frame seamlessly returns to `direct_relock || discovery_slice`!
    exec.0.store(0, Ordering::Relaxed);
    let rep_norm = det
        .apply_frame_into_with_executor(&f_jump_b, &mut out, &exec)
        .expect("back normal");
    assert_eq!(rep_norm.direct_relock_hits, 6);
    assert_eq!(rep_norm.rois, 0);
    assert!(rep_norm.discovery_slice.is_some());
    assert_eq!(exec.0.load(Ordering::Relaxed), 1);
}

#[test]
#[ignore = "1280x720 UYVY 5-locked + 1-border/missed-tag --release benchmark (AVG/P50/P90/P99/MAX)"]
#[allow(clippy::print_stderr, unsafe_code)]
fn bench_2core_uyvy_720p_border_and_missed_tag() {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};

    type JobFn = unsafe fn(*const ());
    struct PoolState {
        epoch: u64,
        done_epoch: u64,
        shutdown: bool,
        task: Option<(*const (), JobFn)>,
    }
    unsafe impl Send for PoolState {}

    struct Persistent2CoreExecutor {
        state: Arc<(Mutex<PoolState>, Condvar)>,
        barriers: AtomicUsize,
        _worker: std::thread::JoinHandle<()>,
    }
    impl Persistent2CoreExecutor {
        fn new() -> Self {
            let state = Arc::new((
                Mutex::new(PoolState {
                    epoch: 0,
                    done_epoch: 0,
                    shutdown: false,
                    task: None,
                }),
                Condvar::new(),
            ));
            let s2 = Arc::clone(&state);
            let worker = std::thread::spawn(move || {
                let (lock, cvar) = &*s2;
                let mut seen = 0u64;
                loop {
                    let job = {
                        let mut g = lock.lock().unwrap();
                        while g.epoch == seen && !g.shutdown {
                            g = cvar.wait(g).unwrap();
                        }
                        if g.shutdown {
                            break;
                        }
                        seen = g.epoch;
                        g.task.take()
                    };
                    if let Some((ptr, f)) = job {
                        unsafe { f(ptr) };
                    }
                    let mut g = lock.lock().unwrap();
                    g.done_epoch = seen;
                    cvar.notify_one();
                }
            });
            Self {
                state,
                barriers: AtomicUsize::new(0),
                _worker: worker,
            }
        }
    }
    impl Drop for Persistent2CoreExecutor {
        fn drop(&mut self) {
            let (lock, cvar) = &*self.state;
            let mut g = lock.lock().unwrap();
            g.shutdown = true;
            cvar.notify_all();
        }
    }
    impl eidos_core::BandExecutor for Persistent2CoreExecutor {
        fn worker_count(&self) -> usize {
            2
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            if total_rows == 1 {
                f(0, 0..1);
                return;
            }
            let mid = total_rows / 2;
            let ctx = (&f, mid..total_rows);
            unsafe fn run_one<F: Fn(usize, core::ops::Range<usize>) + Sync>(ptr: *const ()) {
                let (f, range) = unsafe { &*(ptr as *const (&F, core::ops::Range<usize>)) };
                f(1, range.clone());
            }
            let (lock, cvar) = &*self.state;
            let my_epoch = {
                let mut g = lock.lock().unwrap();
                g.epoch += 1;
                g.task = Some((core::ptr::from_ref(&ctx).cast(), run_one::<F>));
                cvar.notify_one();
                g.epoch
            };
            f(0, 0..mid);
            let mut g = lock.lock().unwrap();
            while g.done_epoch < my_epoch {
                g = cvar.wait(g).unwrap();
            }
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let exec2 = Persistent2CoreExecutor::new();

    let add_clutter = |base: &FrameLease, tags: &[(u32, usize, usize, usize)]| -> FrameLease {
        let (w, h) = (1280usize, 720usize);
        let mut buf = base.planes()[0].data().to_vec();
        let draw_rect = |pixels: &mut [u8], x0: usize, y0: usize, rw: usize, rh: usize, v: u8| {
            for y in y0..(y0 + rh).min(h) {
                let row = y * w;
                for x in x0..(x0 + rw).min(w) {
                    pixels[row + x] = v;
                }
            }
        };
        for i in 0..28usize {
            let cx = 40 + (i * 197) % (w - 160);
            let cy = 24 + (i * 131) % (h - 90);
            let rw = 36 + (i * 17) % 44;
            let rh = 32 + (i * 23) % 40;
            let near_tag = tags.iter().any(|&(_, tx, ty, cell)| {
                let side = cell * 6 + 24;
                cx + rw + 20 > tx && cx < tx + side && cy + rh + 20 > ty && cy < ty + side
            });
            if near_tag {
                continue;
            }
            draw_rect(&mut buf, cx, cy, rw, rh, 24);
            draw_rect(
                &mut buf,
                cx + 6,
                cy + 6,
                rw.saturating_sub(12),
                rh.saturating_sub(12),
                215,
            );
        }
        eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &buf).expect("clutter r8")
    };

    let base_5: [(u32, usize, usize, usize); 5] = [
        (3, 120, 80, 14),
        (5, 480, 80, 14),
        (6, 840, 80, 14),
        (7, 200, 420, 14),
        (8, 640, 420, 14),
    ];
    let build_scene = |extra: Option<(u32, usize, usize, usize)>| {
        let mut tags = base_5.to_vec();
        if let Some(t) = extra {
            tags.push(t);
        }
        let r8 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags);
        pack_r8_to_direct_format(&add_clutter(&r8, &tags), FourCc::UYVY).0
    };

    let f_6_int = build_scene(Some((20, 980, 400, 14)));
    let f_border_1px = build_scene(Some((20, 1230, 320, 8)));
    let f_border_flush = build_scene(Some((20, 1232, 320, 8)));
    let f_occluded = build_scene(None);
    // 4-step orthogonal 22 px diamond (> max_corner_jump=18 px every frame,
    // inside fallback ROI every frame -> exercises parallel relock || fallback_roi).
    let f_d0 = build_scene(Some((20, 980, 380, 14)));
    let f_d1 = build_scene(Some((20, 1002, 380, 14)));
    let f_d2 = build_scene(Some((20, 1002, 402, 14)));
    let f_d3 = build_scene(Some((20, 980, 402, 14)));

    let stats = |v: &mut Vec<f64>| -> (f64, f64, f64, f64, f64) {
        let avg = v.iter().sum::<f64>() / v.len().max(1) as f64;
        v.sort_by(|a, b| a.total_cmp(b));
        let n = v.len();
        (
            avg,
            v[n / 2],
            v[(n * 90) / 100],
            v[(n * 99) / 100],
            v[n - 1],
        )
    };

    let run_seq = |label: &str, warm_frame: &FrameLease, frames: &[&FrameLease], two_core: bool| {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(12)
            .with_max_discovery_quads_per_slice(16);
        let mut out = TrackedTagOutput::default();
        for _ in 0..16 {
            if two_core {
                det.apply_frame_into_with_executor(warm_frame, &mut out, &exec2)
                    .expect("warm");
            } else {
                det.apply_frame_into(warm_frame, &mut out).expect("warm");
            }
        }
        exec2.barriers.store(0, Ordering::Relaxed);
        let mut us_all = Vec::with_capacity(120);
        let mut total_tags = 0usize;
        let mut sl_frames = 0usize;
        let mut fb_frames = 0usize;
        for i in 0..120usize {
            let f = frames[i % frames.len()];
            let t0 = std::time::Instant::now();
            let rep = if two_core {
                det.apply_frame_into_with_executor(f, &mut out, &exec2)
                    .expect("frame")
            } else {
                det.apply_frame_into(f, &mut out).expect("frame")
            };
            us_all.push(t0.elapsed().as_secs_f64() * 1e6);
            total_tags += out.validated.kept.items.len();
            if rep.discovery_slice.is_some() {
                sl_frames += 1;
            }
            if rep.rois > 0 {
                fb_frames += 1;
            }
        }
        let bar_f = if two_core {
            exec2.barriers.load(Ordering::Relaxed) as f64 / 120.0
        } else {
            0.0
        };
        let (avg, p50, p90, p99, max) = stats(&mut us_all);
        eprintln!(
            "{label:<40} | AVG={avg:6.1} | P50={p50:6.1} | P90={p90:6.1} | P99={p99:6.1} | MAX={max:6.1} us | tags={:.2} | bar/f={bar_f:.2} | sl={sl_frames:3}/120 | fb={fb_frames:3}/120",
            total_tags as f64 / 120.0,
        );
    };

    let occ_cycle: [&FrameLease; 12] = [
        &f_occluded,
        &f_occluded,
        &f_occluded,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
        &f_6_int,
    ];
    let jump_cycle: [&FrameLease; 4] = [&f_d1, &f_d2, &f_d3, &f_d0];

    run_seq(
        "2c 6-tag interior 1280x720 UYVY",
        &f_6_int,
        &[&f_6_int],
        true,
    );
    run_seq(
        "2c 5-int+1-border(1px) 1280x720 UYVY",
        &f_border_1px,
        &[&f_border_1px],
        true,
    );
    run_seq(
        "2c 5-int+1-border(flush) 1280x720 UYVY",
        &f_border_flush,
        &[&f_border_flush],
        true,
    );
    run_seq(
        "1c 5-int+1-occluded(3/12) 1280x720 UYVY",
        &f_6_int,
        &occ_cycle,
        false,
    );
    run_seq(
        "2c 5-int+1-occluded(3/12) 1280x720 UYVY",
        &f_6_int,
        &occ_cycle,
        true,
    );
    run_seq(
        "1c 5-int+1-miss-roi(every) 720p UYVY",
        &f_d0,
        &jump_cycle,
        false,
    );
    run_seq(
        "2c 5-int+1-miss-roi(every) 720p UYVY",
        &f_d0,
        &jump_cycle,
        true,
    );
}

#[test]
fn split_coarse_slices_720p_slices16_recalls_midline_giant_and_seam_tags_with_bounded_level_pixels()
{
    let dict36 = &eidos_aruco::dictionaries::DICT_APRILTAG_36H11;
    let dict16 = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let (w, h) = (1280usize, 720usize);

    // 1. Seam-straddling sweep (y = 240, 360, 480) across small, medium, large,
    //    and giant close-up tags (32..528 px) on 1280x720 UYVY with slices=16:
    //    proves zero dead zone across fine strips (4..15), 3-way split shift=3
    //    bands (1..3), and whole-frame shift=4 giant sweep (0), including odd offsets.
    for &(cell_px, side_px, y_off) in &[
        (4usize, 32usize, 0usize),
        (6, 48, 3),
        (8, 64, 5),
        (10, 80, 0),
        (12, 96, 7),
        (16, 128, 3),
        (20, 160, 11),
        (24, 192, 5),
        (30, 240, 9),
        (45, 360, 0),
        (60, 480, 7),
        (66, 528, 0),
    ] {
        // Test midline y=360 for all sizes, and also test the 3-way coarse seam
        // at y=240 for medium sizes (64..160 px) that rely on shift=3 overlap.
        let centers: &[usize] = if (64..=160).contains(&side_px) {
            &[h / 3, h / 2, (2 * h) / 3]
        } else {
            &[h / 2]
        };
        for &cy in centers {
            let ty = (cy + y_off)
                .saturating_sub(side_px / 2)
                .clamp(16, h.saturating_sub(side_px + 16));
            let tx = (w / 2 + y_off).saturating_sub(side_px / 2).max(16);
            let r8 = multi_tag_scene(
                ArucoDictionaryKind::AprilTag36h11,
                w,
                h,
                &[(9, tx, ty, cell_px)],
            );
            let (uyvy, _) = pack_r8_to_direct_format(&r8, FourCc::UYVY);
            let mut det = TrackedTagDetector::new_fast_coarse(dict36)
                .with_discovery_slices(16)
                .with_max_discovery_quads_per_slice(16);
            let mut out = TrackedTagOutput::default();
            let mut found = false;
            let mut max_level_px = 0u64;
            for _ in 0..16 {
                let rep = det.apply_frame_into(&uyvy, &mut out).expect("seam 720p");
                max_level_px = max_level_px.max(rep.level_pixels);
                if out.validated.kept.items.iter().any(|d| d.id == 9) {
                    found = true;
                    break;
                }
            }
            assert!(
                found,
                "seam-straddling (cy={cy}) {side_px}x{side_px} px (y_off={y_off}) 36h11 tag must be detected within 16 slices"
            );
            // Every slice (shift=4: 3600 px, shift=3 third: 6720 px, shift=2 fine strip: <=10560 px)
            // must stay well below the old 14,400 px whole-frame shift=3 spike!
            assert!(
                max_level_px <= 11_000,
                "slice level_pixels {max_level_px} exceeded 11,000 px cap (old sl=0 was 14,400 px)"
            );
        }
    }

    // 2. Verify exact per-slice pixel budget across all 16 slices on 1280x720
    //    with 6 locked 16h5 tags on 2-core overlapped executor.
    let tags_6: [(u32, usize, usize, usize); 6] = [
        (3, 120, 80, 14),
        (5, 480, 80, 14),
        (6, 840, 80, 14),
        (7, 200, 420, 14),
        (8, 640, 420, 14),
        (20, 980, 420, 14),
    ];
    let (uyvy6, _) = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, w, h, &tags_6),
        FourCc::UYVY,
    );
    let exec2 = TestScopedExecutor(&[1, 1]);
    let mut det = TrackedTagDetector::new_fast_coarse(dict16)
        .with_discovery_slices(16)
        .with_max_discovery_quads_per_slice(16);
    let mut out = TrackedTagOutput::default();
    for _ in 0..18 {
        det.apply_frame_into_with_executor(&uyvy6, &mut out, &exec2)
            .expect("warm 6-tag");
    }
    assert_eq!(out.validated.kept.items.len(), 6);
    for _ in 0..16 {
        let rep = det
            .apply_frame_into_with_executor(&uyvy6, &mut out, &exec2)
            .expect("sweep 16 slices");
        assert_eq!(rep.direct_relock_hits, 6);
        let sl = rep.discovery_slice.expect("steady slice");
        match sl {
            0 => assert_eq!(rep.level_pixels, 80 * 45, "sl=0 must be 80x45 shift=4"),
            1..=3 => assert_eq!(
                rep.level_pixels,
                160 * 42,
                "sl={sl} must be 160x42 overlapping third shift=3"
            ),
            _ => assert!(
                rep.level_pixels <= 320 * 34,
                "fine strip sl={sl} pixels {} unexpectedly large",
                rep.level_pixels
            ),
        }
    }
}

#[test]
#[ignore = "1280x720 UYVY slices=16 per-tier (s0 shift=4 vs s1..2 shift=3 halves vs s3..15 fine) --release bench"]
#[allow(clippy::print_stderr, unsafe_code)]
fn bench_2core_uyvy_720p_slices16_flat_det_max() {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};

    type JobFn = unsafe fn(*const ());
    struct PoolState {
        epoch: u64,
        done_epoch: u64,
        shutdown: bool,
        task: Option<(*const (), JobFn)>,
    }
    unsafe impl Send for PoolState {}

    struct Persistent2CoreExecutor {
        state: Arc<(Mutex<PoolState>, Condvar)>,
        barriers: AtomicUsize,
        _worker: std::thread::JoinHandle<()>,
    }
    impl Persistent2CoreExecutor {
        fn new() -> Self {
            let state = Arc::new((
                Mutex::new(PoolState {
                    epoch: 0,
                    done_epoch: 0,
                    shutdown: false,
                    task: None,
                }),
                Condvar::new(),
            ));
            let s2 = Arc::clone(&state);
            let worker = std::thread::spawn(move || {
                let (lock, cvar) = &*s2;
                let mut seen = 0u64;
                loop {
                    let job = {
                        let mut g = lock.lock().unwrap();
                        while g.epoch == seen && !g.shutdown {
                            g = cvar.wait(g).unwrap();
                        }
                        if g.shutdown {
                            break;
                        }
                        seen = g.epoch;
                        g.task.take()
                    };
                    if let Some((ptr, f)) = job {
                        unsafe { f(ptr) };
                    }
                    let mut g = lock.lock().unwrap();
                    g.done_epoch = seen;
                    cvar.notify_one();
                }
            });
            Self {
                state,
                barriers: AtomicUsize::new(0),
                _worker: worker,
            }
        }
    }
    impl Drop for Persistent2CoreExecutor {
        fn drop(&mut self) {
            let (lock, cvar) = &*self.state;
            let mut g = lock.lock().unwrap();
            g.shutdown = true;
            cvar.notify_all();
        }
    }
    impl eidos_core::BandExecutor for Persistent2CoreExecutor {
        fn worker_count(&self) -> usize {
            2
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            if total_rows == 1 {
                f(0, 0..1);
                return;
            }
            let mid = total_rows / 2;
            let ctx = (&f, mid..total_rows);
            unsafe fn run_one<F: Fn(usize, core::ops::Range<usize>) + Sync>(ptr: *const ()) {
                let (f, range) = unsafe { &*(ptr as *const (&F, core::ops::Range<usize>)) };
                f(1, range.clone());
            }
            let (lock, cvar) = &*self.state;
            let my_epoch = {
                let mut g = lock.lock().unwrap();
                g.epoch += 1;
                g.task = Some((core::ptr::from_ref(&ctx).cast(), run_one::<F>));
                cvar.notify_one();
                g.epoch
            };
            f(0, 0..mid);
            let mut g = lock.lock().unwrap();
            while g.done_epoch < my_epoch {
                g = cvar.wait(g).unwrap();
            }
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            self.barriers.fetch_add(1, Ordering::Relaxed);
            if total_rows == 0 {
                return;
            }
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let exec2 = Persistent2CoreExecutor::new();

    let add_clutter = |base: &FrameLease,
                       w: usize,
                       h: usize,
                       tags: &[(u32, usize, usize, usize)]|
     -> FrameLease {
        let mut buf = base.planes()[0].data().to_vec();
        let draw_rect = |pixels: &mut [u8], x0: usize, y0: usize, rw: usize, rh: usize, v: u8| {
            for y in y0..(y0 + rh).min(h) {
                let row = y * w;
                for x in x0..(x0 + rw).min(w) {
                    pixels[row + x] = v;
                }
            }
        };
        for i in 0..36usize {
            let cx = 40 + (i * 197) % (w - 160);
            let cy = 24 + (i * 131) % (h - 90);
            let rw = 36 + (i * 17) % 48;
            let rh = 32 + (i * 23) % 44;
            let near_tag = tags.iter().any(|&(_, tx, ty, cell)| {
                let side = cell * 6 + 24;
                cx + rw + 20 > tx && cx < tx + side && cy + rh + 20 > ty && cy < ty + side
            });
            if near_tag {
                continue;
            }
            draw_rect(&mut buf, cx, cy, rw, rh, 24);
            draw_rect(
                &mut buf,
                cx + 6,
                cy + 6,
                rw.saturating_sub(12),
                rh.saturating_sub(12),
                215,
            );
            draw_rect(&mut buf, cx + 10, cy + rh / 2, rw.saturating_sub(20), 4, 30);
        }
        eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &buf).expect("clutter r8")
    };

    let tags_6_720: Vec<(u32, usize, usize, usize)> = vec![
        (3, 120, 80, 14),
        (5, 480, 80, 14),
        (6, 840, 80, 14),
        (7, 200, 420, 14),
        (8, 640, 420, 14),
        (20, 980, 420, 14),
    ];
    let r8_6_720 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags_6_720);
    let uyvy_6_720_clean = pack_r8_to_direct_format(&r8_6_720, FourCc::UYVY).0;
    let uyvy_6_720_clutter = pack_r8_to_direct_format(
        &add_clutter(&r8_6_720, 1280, 720, &tags_6_720),
        FourCc::UYVY,
    )
    .0;

    let tags_giant_720: Vec<(u32, usize, usize, usize)> = vec![(7, 460, 180, 60)]; // 360x360 midline-straddling
    let uyvy_giant_720 = pack_r8_to_direct_format(
        &multi_tag_scene(
            ArucoDictionaryKind::AprilTag16h5,
            1280,
            720,
            &tags_giant_720,
        ),
        FourCc::UYVY,
    )
    .0;

    let mut tags_30 = Vec::with_capacity(30);
    let mut id = 0u32;
    for row in 0..5usize {
        for col in 0..6usize {
            tags_30.push((id, 70 + col * 190, 50 + row * 175, 16usize));
            id += 1;
        }
    }
    let uyvy_30_960 = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 960, &tags_30),
        FourCc::UYVY,
    )
    .0;

    let stats = |v: &mut Vec<f64>| -> (f64, f64, f64, f64, f64) {
        if v.is_empty() {
            return (0.0, 0.0, 0.0, 0.0, 0.0);
        }
        let avg = v.iter().sum::<f64>() / v.len() as f64;
        v.sort_by(|a, b| a.total_cmp(b));
        let n = v.len();
        (
            avg,
            v[n / 2],
            v[(n * 90) / 100],
            v[(n * 99) / 100],
            v[n - 1],
        )
    };

    let run_case = |label: &str, frame: &FrameLease, expected: usize, slices: u8| {
        let mut det = TrackedTagDetector::new_fast_coarse(dict)
            .with_discovery_slices(slices)
            .with_max_discovery_quads_per_slice(16);
        let mut out = TrackedTagOutput::default();
        for _ in 0..usize::from(slices) + 4 {
            det.apply_frame_into_with_executor(frame, &mut out, &exec2)
                .expect("warm");
        }
        exec2.barriers.store(0, Ordering::Relaxed);
        let mut all_us = Vec::with_capacity(160);
        let mut s0_us = Vec::new();
        let mut s12_us = Vec::new();
        let mut s_fine_us = Vec::new();
        let mut total_tags = 0usize;
        for _ in 0..160usize {
            let t0 = std::time::Instant::now();
            let rep = det
                .apply_frame_into_with_executor(frame, &mut out, &exec2)
                .expect("frame");
            let us = t0.elapsed().as_secs_f64() * 1e6;
            all_us.push(us);
            total_tags += out.validated.kept.items.len();
            match rep.discovery_slice {
                Some(0) => s0_us.push(us),
                Some(1..=3) => s12_us.push(us),
                Some(_) => s_fine_us.push(us),
                None => {}
            }
        }
        let bar_f = exec2.barriers.load(Ordering::Relaxed) as f64 / 160.0;
        let (avg, p50, p90, p99, max) = stats(&mut all_us);
        let (_, s0_p50, _, _, s0_max) = stats(&mut s0_us);
        let (_, s12_p50, _, _, s12_max) = stats(&mut s12_us);
        let (_, sf_p50, _, _, sf_max) = stats(&mut s_fine_us);
        eprintln!(
            "{label:<36} | AVG={avg:6.1} | P50={p50:6.1} | P90={p90:6.1} | P99={p99:6.1} | MAX={max:6.1} us | tags={:.1}/{expected} | bar/f={bar_f:.2} | s0={s0_p50:5.1}/{s0_max:5.1} | s1..3={s12_p50:5.1}/{s12_max:5.1} | s4+={sf_p50:5.1}/{sf_max:5.1}",
            total_tags as f64 / 160.0,
        );
    };

    run_case("2c 6-tag clean   1280x720 sl=16", &uyvy_6_720_clean, 6, 16);
    run_case(
        "2c 6-tag clutter 1280x720 sl=16",
        &uyvy_6_720_clutter,
        6,
        16,
    );
    run_case("2c 1-giant(360px)1280x720 sl=16", &uyvy_giant_720, 1, 16);
    run_case("2c 30-tag board  1280x960 sl=12", &uyvy_30_960, 30, 12);
}

#[test]
#[ignore = "Per-stage --release profiler (box4, adaptive_mean, contours+quad_fit, clutter decode, direct_relock 6/30 tags)"]
#[allow(clippy::print_stderr)]
fn bench_stage_breakdown_720p_clutter_and_30tag() {
    use eidos_aruco::{
        ArucoDetections, ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads, CandidateQuadFinder,
        CandidateQuadFinderConfig, CornerRefineCornersArgs, CornerRefiner, CornerRefinerConfig,
        DecodeSubpixelQuadsArgs, MarkerValidationConfig, RefinedCorners, RefinedQuad,
        RelockCandidate, RunComponentFilter,
    };
    use eidos_mask::CompactRunImage;

    let dict = &eidos_aruco::dictionaries::DICT_APRILTAG_16H5;
    let add_clutter = |base: &FrameLease,
                       w: usize,
                       h: usize,
                       tags: &[(u32, usize, usize, usize)]|
     -> FrameLease {
        let mut buf = base.planes()[0].data().to_vec();
        let draw_rect = |pixels: &mut [u8], x0: usize, y0: usize, rw: usize, rh: usize, v: u8| {
            for y in y0..(y0 + rh).min(h) {
                let row = y * w;
                for x in x0..(x0 + rw).min(w) {
                    pixels[row + x] = v;
                }
            }
        };
        for i in 0..36usize {
            let cx = 40 + (i * 197) % (w - 160);
            let cy = 24 + (i * 131) % (h - 90);
            let rw = 36 + (i * 17) % 48;
            let rh = 32 + (i * 23) % 44;
            let near_tag = tags.iter().any(|&(_, tx, ty, cell)| {
                let side = cell * 6 + 24;
                cx + rw + 20 > tx && cx < tx + side && cy + rh + 20 > ty && cy < ty + side
            });
            if near_tag {
                continue;
            }
            draw_rect(&mut buf, cx, cy, rw, rh, 24);
            draw_rect(
                &mut buf,
                cx + 6,
                cy + 6,
                rw.saturating_sub(12),
                rh.saturating_sub(12),
                215,
            );
            draw_rect(&mut buf, cx + 10, cy + rh / 2, rw.saturating_sub(20), 4, 30);
        }
        eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &buf).expect("clutter r8")
    };

    let tags_6: Vec<(u32, usize, usize, usize)> = vec![
        (3, 120, 80, 14),
        (5, 480, 80, 14),
        (6, 840, 80, 14),
        (7, 200, 420, 14),
        (8, 640, 420, 14),
        (20, 980, 420, 14),
    ];
    let r8_6 = multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 720, &tags_6);
    let uyvy_6_clutter =
        pack_r8_to_direct_format(&add_clutter(&r8_6, 1280, 720, &tags_6), FourCc::UYVY).0;

    let mut tags_30 = Vec::with_capacity(30);
    let mut id = 0u32;
    for row in 0..5usize {
        for col in 0..6usize {
            tags_30.push((id, 70 + col * 190, 50 + row * 175, 16usize));
            id += 1;
        }
    }
    let uyvy_30 = pack_r8_to_direct_format(
        &multi_tag_scene(ArucoDictionaryKind::AprilTag16h5, 1280, 960, &tags_30),
        FourCc::UYVY,
    )
    .0;

    fn bench(name: &str, iters: usize, mut f: impl FnMut()) {
        for _ in 0..20 {
            f();
        }
        let mut v = Vec::with_capacity(iters);
        for _ in 0..iters {
            let t0 = std::time::Instant::now();
            f();
            v.push(t0.elapsed().as_secs_f64() * 1e6);
        }
        let avg = v.iter().sum::<f64>() / v.len() as f64;
        v.sort_by(|a, b| a.total_cmp(b));
        let n = v.len();
        eprintln!(
            "{name:<42} | AVG={avg:6.2} | P50={:6.2} | P90={:6.2} | P99={:6.2} | MAX={:6.2} us",
            v[n / 2],
            v[(n * 90) / 100],
            v[(n * 99) / 100],
            v[n - 1],
        );
    }

    // 1. box4_coarse_row_direct alone (32 rows of 320 px = 1 fine slice on 1280x720 UYVY)
    let mut tmp_row = vec![0u8; 320];
    let plane0 = &uyvy_6_clutter.planes()[0];
    let src_data = plane0.data();
    let src_stride = plane0.stride();
    bench("1) box4_coarse (32x320 UYVY)", 400, || {
        for y in 0..32usize {
            let off = (y * 4 + 2) * src_stride;
            eidos_frame::box4_coarse_row_direct(
                eidos_frame::DirectLumaFormat::Uyvy,
                &src_data[off..off + 2560],
                &src_data[off..off + 2560],
                &mut tmp_row,
                320,
            );
        }
        std::hint::black_box(&tmp_row);
    });

    // 2. Fused box4 + adaptive_mean compact runs (rows 40..72 of 180 = 1 fine strip on 720p clutter)
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut runs = CompactRunImage::default();
    bench("2) box4+adaptive_mean (32x320 clutter)", 400, || {
        mask_prep
            .apply_coarse_downscaled_runs_row_range_with_executor(
                &uyvy_6_clutter,
                2,
                40,
                72,
                &mut runs,
                &eidos_core::InlineExecutor,
            )
            .expect("mask");
    });

    // 3. Contours + CCL + DP quad fit on that 32x320 clutter strip
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_side: 3,
        ..CandidateQuadFinderConfig::default()
    });
    let mut quads = ArucoQuads::default();
    let filter = RunComponentFilter {
        skip_boxes: &[],
        max_kept: 48,
        min_side_override: 0,
        clip_top: true,
        clip_bot: true,
    };
    bench("3) CCL+contours+DP quads (32x320 clutter)", 400, || {
        finder
            .apply_runs_filtered_into_with_executor(
                &runs,
                filter,
                &mut quads,
                &eidos_core::InlineExecutor,
            )
            .expect("quads");
    });

    // Build subpixel clutter quads from strip (excluding true tags)
    let mut sub_clutter = RefinedCorners::default();
    for q in &quads.items {
        let corners = q.corners.map(|p| eidos_aruco::PointF {
            x: (p.x as f32 + 0.5) * 4.0,
            y: ((p.y + 40) as f32 + 0.5) * 4.0,
        });
        let cx = (corners[0].x + corners[2].x) * 0.5;
        let cy = (corners[0].y + corners[2].y) * 0.5;
        let is_tag = tags_6.iter().any(|&(_, tx, ty, c)| {
            let s = (c * 6) as f32;
            cx >= tx as f32 - 8.0
                && cx <= tx as f32 + s + 8.0
                && cy >= ty as f32 - 8.0
                && cy <= ty as f32 + s + 8.0
        });
        if !is_tag {
            sub_clutter.items.push(RefinedQuad {
                corners,
                refined: false,
            });
        }
    }
    let mut dec = TrackedTagStages::fast(dict).decoder;
    let mut dec_out = ArucoDetections::default();
    let mut dec_cor = RefinedCorners::default();
    let clutter_n = sub_clutter.items.len();
    bench(
        &format!("4) decode clutter quads (n={clutter_n})"),
        400,
        || {
            dec.apply_subpixel_into_with_executor(
                DecodeSubpixelQuadsArgs {
                    frame: (&uyvy_6_clutter).into(),
                    quads: &sub_clutter,
                },
                &mut dec_out,
                &mut dec_cor,
                &eidos_core::InlineExecutor,
            )
            .expect("decode");
        },
    );
    let rep = dec.last_report();
    eprintln!(
        "   clutter decode report: in={} decoded={} rej={} border_rej={} corr_rej={} val_rej={} weak_ref={}",
        rep.input_count,
        rep.decoded_count,
        rep.rejected_count,
        rep.border_reject_count,
        rep.correction_reject_count,
        rep.validation_reject_count,
        rep.weak_refine_count,
    );

    // 5. Direct relock: 6 tags (1c) and 30 tags (1c) + corner refiner alone on 6/30 tags
    let make_cands = |tags: &[(u32, usize, usize, usize)]| -> Vec<RelockCandidate> {
        tags.iter()
            .map(|&(id, x, y, c)| {
                let s = (c * 6) as f32;
                let (x0, y0) = (x as f32, y as f32);
                RelockCandidate {
                    expected_id: id,
                    corners: [
                        eidos_aruco::PointF { x: x0, y: y0 },
                        eidos_aruco::PointF { x: x0 + s, y: y0 },
                        eidos_aruco::PointF {
                            x: x0 + s,
                            y: y0 + s,
                        },
                        eidos_aruco::PointF { x: x0, y: y0 + s },
                    ],
                    max_corner_jump: 18.0,
                }
            })
            .collect()
    };
    let cands_6 = make_cands(&tags_6);
    let cands_30 = make_cands(&tags_30);
    let mut matched = Vec::new();
    bench("5a) direct_relock 6 tags (1c UYVY)", 400, || {
        dec.relock_subpixel_into_with_executor(
            &uyvy_6_clutter,
            &cands_6,
            CornerRefinerConfig::FAST,
            dict.marker_size + 2,
            MarkerValidationConfig::DEFAULT,
            &mut dec_out,
            &mut dec_cor,
            &mut matched,
            &eidos_core::InlineExecutor,
        )
        .expect("relock 6");
    });
    assert_eq!(matched.len(), 6);
    bench("5b) direct_relock 30 tags (1c UYVY)", 200, || {
        dec.relock_subpixel_into_with_executor(
            &uyvy_30,
            &cands_30,
            CornerRefinerConfig::FAST,
            dict.marker_size + 2,
            MarkerValidationConfig::DEFAULT,
            &mut dec_out,
            &mut dec_cor,
            &mut matched,
            &eidos_core::InlineExecutor,
        )
        .expect("relock 30");
    });
    assert_eq!(matched.len(), 30);

    // 6. CornerRefiner::FAST alone on 6 tags & 30 tags (isolates refine vs decode+validate)
    let mut refiner =
        CornerRefiner::new(CornerRefinerConfig::FAST).with_marker_cells(dict.marker_size + 2);
    let refined_in_6 = RefinedCorners {
        items: cands_6
            .iter()
            .map(|c| RefinedQuad {
                corners: c.corners,
                refined: false,
            })
            .collect(),
    };
    let refined_in_30 = RefinedCorners {
        items: cands_30
            .iter()
            .map(|c| RefinedQuad {
                corners: c.corners,
                refined: false,
            })
            .collect(),
    };
    let mut ref_out = RefinedCorners::default();
    bench("6a) CornerRefiner::FAST 6 tags (1c)", 400, || {
        refiner
            .apply_corners_into_with_executor(
                CornerRefineCornersArgs {
                    frame: (&uyvy_6_clutter).into(),
                    corners: &refined_in_6,
                },
                &mut ref_out,
                &eidos_core::InlineExecutor,
            )
            .expect("ref 6");
    });
    bench("6b) CornerRefiner::FAST 30 tags (1c)", 200, || {
        refiner
            .apply_corners_into_with_executor(
                CornerRefineCornersArgs {
                    frame: (&uyvy_30).into(),
                    corners: &refined_in_30,
                },
                &mut ref_out,
                &eidos_core::InlineExecutor,
            )
            .expect("ref 30");
    });

    // 7. Exact s0 (shift=4) vs s1..3 (shift=3 thirds, 42x160) vs s4+ (shift=2 strips, 33x320)
    //    per-stage breakdown on 1280x720 UYVY 6-tag clutter with real skip_boxes & min_side_override!
    {
        eprintln!(
            "\n--- s0 vs s1..3 (42x160 shift=3) vs s4+ (33x320 shift=2) clutter breakdown ---"
        );
        let known_corners: Vec<[eidos_aruco::PointF; 4]> = tags_6
            .iter()
            .map(|&(_, x, y, c)| {
                let s = (c * 6) as f32;
                let (x0, y0) = (x as f32, y as f32);
                [
                    eidos_aruco::PointF { x: x0, y: y0 },
                    eidos_aruco::PointF { x: x0 + s, y: y0 },
                    eidos_aruco::PointF {
                        x: x0 + s,
                        y: y0 + s,
                    },
                    eidos_aruco::PointF { x: x0, y: y0 + s },
                ]
            })
            .collect();
        let make_skip_boxes = |shift: u32, row_start: usize, row_end: usize, level_w: usize| {
            let mut boxes = Vec::new();
            let max_x_i = (level_w - 1) as i32;
            let max_y_i = (row_end - row_start - 1) as i32;
            for corners in &known_corners {
                let (mut min_x, mut max_x) = (corners[0].x, corners[0].x);
                let (mut min_y, mut max_y) = (corners[0].y, corners[0].y);
                for p in &corners[1..] {
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                    min_y = min_y.min(p.y);
                    max_y = max_y.max(p.y);
                }
                let ly0 = ((min_y as i32) >> shift) - 2;
                let ly1 = ((max_y as i32) >> shift) + 2;
                if ly1 < row_start as i32 || ly0 >= row_end as i32 {
                    continue;
                }
                let lx0 = (((min_x as i32) >> shift) - 2).clamp(0, max_x_i) as u16;
                let lx1 = (((max_x as i32) >> shift) + 2).clamp(0, max_x_i) as u16;
                let by0 = (ly0 - row_start as i32).clamp(0, max_y_i) as u16;
                let by1 = (ly1 - row_start as i32).clamp(0, max_y_i) as u16;
                boxes.push([lx0, by0, lx1, by1]);
            }
            boxes
        };

        let mut tmp_row8 = vec![0u8; 160];
        bench("7a) box8_coarse (42x160 UYVY)", 400, || {
            for y in 0..42usize {
                let off0 = (y * 8 + 4) * src_stride;
                eidos_frame::box8_coarse_row_direct(
                    eidos_frame::DirectLumaFormat::Uyvy,
                    &src_data[off0..off0 + 2560],
                    &src_data[off0..off0 + 2560],
                    &mut tmp_row8,
                    160,
                );
            }
            std::hint::black_box(&tmp_row8);
        });

        let mut finder_s2 = CandidateQuadFinder::new(CandidateQuadFinderConfig {
            min_side: 3,
            min_width: 3,
            min_height: 3,
            solid_max_side: 6,
            dp_hull_fallback_min_side: 6,
            douglas_peucker_min_x100: 50,
            ..CandidateQuadFinderConfig::default()
        });
        let tiers: &[(&str, u32, usize, usize, u32, f32)] = &[
            ("s0  45x80  sh=4 [0..45]", 4, 0, 45, 8, 128.0 * 128.0),
            ("s1  42x160 sh=3 [0..42]", 3, 0, 42, 8, 64.0 * 64.0),
            ("s2  42x160 sh=3 [24..66]", 3, 24, 66, 8, 64.0 * 64.0),
            ("s3  42x160 sh=3 [48..90]", 3, 48, 90, 8, 64.0 * 64.0),
            ("s6  33x320 sh=2 [21..54]", 2, 21, 54, 0, 0.0),
            ("s9  33x320 sh=2 [66..99]", 2, 66, 99, 0, 0.0),
            ("s12 33x320 sh=2 [111..144]", 2, 111, 144, 0, 0.0),
        ];
        for &(label, shift, r0, r1, min_ov, min_sq) in tiers {
            let level_w = 1280usize >> shift;
            let level_h = 720usize >> shift;
            let skips = make_skip_boxes(shift, r0, r1, level_w);
            let filt = RunComponentFilter {
                skip_boxes: &skips,
                max_kept: 48,
                min_side_override: min_ov,
                clip_top: r0 > 0,
                clip_bot: r1 < level_h,
            };
            bench(&format!("{label} mask"), 300, || {
                mask_prep
                    .apply_coarse_downscaled_runs_row_range_with_executor(
                        &uyvy_6_clutter,
                        shift,
                        r0,
                        r1,
                        &mut runs,
                        &eidos_core::InlineExecutor,
                    )
                    .expect("mask");
            });
            let run_cnt = runs.runs().len();
            let mut qrep = eidos_aruco::CandidateQuadRunsReport::default();
            bench(&format!("{label} CCL+DP"), 300, || {
                qrep = finder_s2
                    .apply_runs_filtered_into_with_executor(
                        &runs,
                        filt,
                        &mut quads,
                        &eidos_core::InlineExecutor,
                    )
                    .expect("quads");
            });
            let raw_q = quads.items.len();
            let band_h = runs.height() as i32;
            let clip_top = r0 > 0;
            let clip_bot = r1 < level_h;
            let mut shifted = quads.clone();
            shifted.items.retain_mut(|q| {
                if clip_top && q.corners.iter().any(|p| p.y <= 0) {
                    return false;
                }
                if clip_bot && q.corners.iter().any(|p| p.y >= band_h - 1) {
                    return false;
                }
                for p in &mut q.corners {
                    p.y += r0 as i32;
                }
                true
            });
            let mut sub = RefinedCorners::default();
            eidos_aruco::rescale_quads_subpixel(
                &shifted,
                (level_w, level_h),
                (1280, 720),
                eidos_aruco::SUBPIXEL_QUAD_EDGE_OFFSET,
                &mut sub,
            );
            if min_sq > 0.0 {
                sub.items.retain(|q| {
                    let mut s = 0.0f32;
                    for k in 0..4 {
                        let dx = q.corners[(k + 1) & 3].x - q.corners[k].x;
                        let dy = q.corners[(k + 1) & 3].y - q.corners[k].y;
                        s += dx * dx + dy * dy;
                    }
                    s * 0.25 >= min_sq
                });
            }
            sub.items.retain(|q| {
                let cx = (q.corners[0].x + q.corners[2].x) * 0.5;
                let cy = (q.corners[0].y + q.corners[2].y) * 0.5;
                !tags_6.iter().any(|&(_, tx, ty, c)| {
                    let s = (c * 6) as f32;
                    cx >= tx as f32 - 8.0
                        && cx <= tx as f32 + s + 8.0
                        && cy >= ty as f32 - 8.0
                        && cy <= ty as f32 + s + 8.0
                })
            });
            let dec_n = sub.items.len().min(16);
            sub.items.truncate(dec_n);
            bench(&format!("{label} decode(n={dec_n})"), 300, || {
                dec.apply_subpixel_into_with_executor(
                    DecodeSubpixelQuadsArgs {
                        frame: (&uyvy_6_clutter).into(),
                        quads: &sub,
                    },
                    &mut dec_out,
                    &mut dec_cor,
                    &eidos_core::InlineExecutor,
                )
                .expect("dec");
            });
            let rep = dec.last_report();
            eprintln!(
                "   {label}: runs={run_cnt} comps={} kept={} contours={} raw_q={raw_q} dec_in={dec_n} (border_rej={} corr_rej={} weak_ref={})",
                qrep.component_count,
                qrep.traced_component_count,
                qrep.contour_count,
                rep.border_reject_count,
                rep.correction_reject_count,
                rep.weak_refine_count
            );
        }
    }
}

#[test]
fn tracked_tag_detector_size_stays_small_for_mcu_stacks() {
    let det_bytes = core::mem::size_of::<TrackedTagDetector>();
    assert!(
        det_bytes <= 2048,
        "TrackedTagDetector is {det_bytes} B (> 2048 B MCU stack budget)"
    );
}
