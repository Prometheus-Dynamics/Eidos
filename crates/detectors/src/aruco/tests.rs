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
        frame: &frame,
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
            frame: &frame,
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
        // 1. Steady 2x 96px tags: verify tight ROI shrinks well below old 30,752 px.
        let mut cfg = TrackedTagConfig::FAST_TRACK;
        cfg.tracking.full_search_every = 1000;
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
        //    and sudden reversal (+16 -> -16 px/frame): 100% recall on every tracked frame.
        let deltas: &[isize] = &[
            0, 0, // steady
            4, 4, 4, // +4 px/frame
            8, 8, 8, // +8 px/frame
            16, 16, 16, // +16 px/frame
            0, 0, // abrupt stop from +16
            16, 16, // abrupt start from 0 -> +16
            -16, -16, // abrupt reversal +16 -> -16
        ];
        det.reset();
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
                assert!(rep.tracked_pass, "{kind:?} step={step} expected tracked");
            }
            assert_eq!(
                out.validated.kept.items.len(),
                2,
                "{kind:?} step={step} (dx={dx}) missed tag! rois={:?}",
                det.last_rois()
            );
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
