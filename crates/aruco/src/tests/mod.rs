use super::*;
use eidos_core::{FrameLease, FrameLeaseCompat as _};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

mod corner_accuracy;
mod corner_light;
mod corner_order;
mod corner_refine;
mod decode_policy;
mod dedup;
mod grid_evidence;
mod marker_validation;
mod primitives;
mod subpixel;

#[test]
fn dictionary_reports_real_4x4_50_metadata() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    assert_eq!(dict.marker_size, 4);
    assert_eq!(dict.marker_count, 50);
    assert_eq!(dict.max_correction_bits, 1);
}

#[test]
fn dictionary_integrity_covers_all_supported_families() {
    for (kind, marker_size, marker_count, max_correction_bits) in [
        (ArucoDictionaryKind::Aruco4x4_50, 4, 50, 1),
        (ArucoDictionaryKind::Aruco4x4_100, 4, 100, 1),
        (ArucoDictionaryKind::Aruco4x4_250, 4, 250, 1),
        (ArucoDictionaryKind::Aruco4x4_1000, 4, 1000, 0),
        (ArucoDictionaryKind::Aruco5x5_50, 5, 50, 3),
        (ArucoDictionaryKind::Aruco5x5_100, 5, 100, 3),
        (ArucoDictionaryKind::Aruco5x5_250, 5, 250, 2),
        (ArucoDictionaryKind::Aruco5x5_1000, 5, 1000, 2),
        (ArucoDictionaryKind::Aruco6x6_50, 6, 50, 6),
        (ArucoDictionaryKind::Aruco6x6_100, 6, 100, 5),
        (ArucoDictionaryKind::Aruco6x6_250, 6, 250, 5),
        (ArucoDictionaryKind::Aruco6x6_1000, 6, 1000, 4),
        (ArucoDictionaryKind::Aruco7x7_50, 7, 50, 9),
        (ArucoDictionaryKind::Aruco7x7_100, 7, 100, 8),
        (ArucoDictionaryKind::Aruco7x7_250, 7, 250, 8),
        (ArucoDictionaryKind::Aruco7x7_1000, 7, 1000, 6),
        (ArucoDictionaryKind::ArucoOriginal, 5, 1024, 0),
        (ArucoDictionaryKind::ArucoMip36h12, 6, 250, 12),
        (ArucoDictionaryKind::AprilTag16h5, 4, 30, 0),
        (ArucoDictionaryKind::AprilTag25h9, 5, 35, 0),
        (ArucoDictionaryKind::AprilTag36h10, 6, 2320, 0),
        (ArucoDictionaryKind::AprilTag36h11, 6, 587, 5),
    ] {
        let dict = dictionary(kind);
        assert_eq!(dict.marker_size, marker_size);
        assert_eq!(dict.marker_count, marker_count);
        assert_eq!(dict.marker_len(), marker_count);
        assert_eq!(dict.max_correction_bits, max_correction_bits);

        let decoder = QuadDecoder::new(dict).max_correction_bits(0);
        for (expected_id, marker) in dict.marker_iter().enumerate() {
            assert_eq!(marker.id, expected_id as u32);
            for rotation in 0..4 {
                let grid = BitGrid::from_marker(dict, marker.id, rotation).expect("grid");
                assert_eq!(grid.size(), marker_size);
                let decoded = decoder.decode_bits(&grid).expect("decode");
                assert_eq!(decoded.id, marker.id);
                assert_eq!(decoded.hamming_distance, 0);
            }
        }
    }
}

/// Every pair of codes (all ids and rotations, and a code against its own
/// other rotations) is at least `2 * max_correction_bits + 1` bits apart, so
/// a correction within the dictionary's maximum is never ambiguous.
#[test]
fn dictionary_max_correction_bits_stay_unambiguous() {
    for kind in [
        ArucoDictionaryKind::Aruco4x4_50,
        ArucoDictionaryKind::Aruco5x5_50,
        ArucoDictionaryKind::Aruco6x6_50,
        ArucoDictionaryKind::AprilTag36h11,
    ] {
        let dict = dictionary(kind);
        let byte_count = crate::dictionary::packed_marker_bytes(dict.marker_size);
        let keys: Vec<u64> = dict
            .marker_iter()
            .flat_map(|marker| {
                marker.rotations.map(|bytes| {
                    bytes[..byte_count]
                        .iter()
                        .fold(0u64, |key, byte| (key << 8) | u64::from(*byte))
                })
            })
            .collect();
        let mut min_distance = u32::MAX;
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                min_distance = min_distance.min((a ^ b).count_ones());
            }
        }
        assert!(
            min_distance > 2 * u32::from(dict.max_correction_bits),
            "{kind:?}: codes {min_distance} bits apart allow at most {} corrections",
            (min_distance - 1) / 2
        );
    }
}

/// The indexed correction search returns what the linear scan returns,
/// whenever the best code is within `max_correction_bits + 1` bits.
#[test]
fn indexed_correction_search_matches_the_linear_scan() {
    for (kind, max) in [
        (ArucoDictionaryKind::AprilTag36h11, 5),
        (ArucoDictionaryKind::AprilTag36h11, 3),
        (ArucoDictionaryKind::Aruco6x6_250, 5),
        (ArucoDictionaryKind::Aruco6x6_1000, 4),
    ] {
        let dict = dictionary(kind);
        let decoder = QuadDecoder::new(dict).max_correction_bits(max);
        let byte_count = crate::dictionary::packed_marker_bytes(dict.marker_size);
        let bits = u32::from(dict.marker_size) * u32::from(dict.marker_size);
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let markers: Vec<_> = dict.marker_iter().collect();
        let (mut decoded, mut near_misses) = (0, 0);
        for trial in 0..1500 {
            // Half the keys are codes with a few flipped bits, half random.
            let mut bytes = if trial % 2 == 0 {
                let marker = markers[(next() as usize) % markers.len()];
                let mut bytes = marker.rotations[(next() % 4) as usize];
                for _ in 0..(next() % (u64::from(max) + 3)) {
                    let bit = (next() % u64::from(bits)) as usize;
                    bytes[bit / 8] ^= 1 << (7 - bit % 8);
                }
                bytes
            } else {
                let mut bytes = [0u8; 7];
                for bit in 0..bits as usize {
                    if next() & 1 == 1 {
                        bytes[bit / 8] |= 1 << (7 - bit % 8);
                    }
                }
                bytes
            };
            bytes[byte_count..].fill(0);
            let key = bytes[..byte_count]
                .iter()
                .fold(0u64, |key, byte| (key << 8) | u64::from(*byte));
            let linear = crate::decode_packed_bytes(dict, max, bytes);
            let indexed = decoder.decode_packed_key(key);
            match (linear, indexed) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a, b, "{kind:?} key {key:#x}");
                    decoded += 1;
                }
                (
                    Err(DecodeReject::TooManyCorrections {
                        best_distance: a, ..
                    }),
                    Err(DecodeReject::TooManyCorrections {
                        best_distance: b, ..
                    }),
                ) => {
                    if a <= max + 1 {
                        assert_eq!(a, b, "{kind:?} key {key:#x}");
                        near_misses += 1;
                    } else {
                        assert!(b > max + 1 && b <= a, "{kind:?} key {key:#x}: {a} vs {b}");
                    }
                }
                (a, b) => panic!("{kind:?} key {key:#x}: {a:?} vs {b:?}"),
            }
        }
        assert!(
            decoded > 400 && near_misses > 20,
            "{kind:?}: {decoded} {near_misses}"
        );
    }
}

#[test]
fn dictionary_validation_lookup_metadata_and_boundaries_are_explicit() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);

    let report = dict.validate();
    assert!(report.is_valid());
    assert_eq!(report.declared_marker_count, 50);
    assert_eq!(report.actual_marker_count, 50);
    assert_eq!(report.duplicate_ids, Vec::<u32>::new());
    assert_eq!(report.collisions, Vec::<DictionaryCollision>::new());

    let lookup = dict.compact_lookup_table();
    assert_eq!(lookup.marker_size, 4);
    assert_eq!(lookup.byte_count, 2);
    assert_eq!(lookup.entries.len(), 50 * 4);
    assert_eq!(lookup.entries[0].id, 0);
    assert_eq!(lookup.entries[0].rotation, 0);

    assert_eq!(
        dict.marker_metadata(3),
        Some(MarkerMetadata {
            id: 3,
            marker_size: 4,
            payload_bits: 16,
            border_bits: 1,
        })
    );
    assert_eq!(
        dict.correction_policy(),
        CorrectionPolicy {
            max_correction_bits: 1,
            inclusive: true,
        }
    );
    assert_eq!(detector_boundary(), ArucoDetectorBoundary::PrimitiveOnly);
}

#[test]
fn bit_grid_round_trips_marker_bytes() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 0, 0).expect("grid");
    assert_eq!(grid.size(), 4);
    assert_eq!(grid.packed_bytes(), [181, 50, 0, 0, 0, 0, 0]);
}

#[test]
fn decoder_accepts_all_marker_rotations() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let decoder = QuadDecoder::new(dict);
    for rotation in 0..4 {
        let grid = BitGrid::from_marker(dict, 7, rotation).expect("grid");
        let decoded = decoder.decode_bits(&grid).expect("decode");
        assert_eq!(decoded.id, 7);
        assert_eq!(decoded.rotation, rotation);
        assert_eq!(decoded.hamming_distance, 0);
    }
}

#[test]
fn decoder_supports_allocation_free_packed_byte_decode() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 9, 1).expect("grid");
    let bytes = grid.packed_bytes();

    let decoded = decode_packed_bytes(dict, 0, bytes).expect("decode");

    assert_eq!(
        decoded,
        DecodedMarker {
            id: 9,
            rotation: 1,
            hamming_distance: 0,
        }
    );
    assert_eq!(
        QuadDecoder::new(dict).decode_packed_bytes(bytes),
        Ok(decoded)
    );
}

#[test]
fn aruco_handoff_contract_types_are_crate_local() {
    let quad = unit_quad_4x4();
    let candidate = CandidateQuad {
        quad,
        source_index: Some(2),
    };
    let grid = SampledGrid {
        candidate_index: 0,
        grid_size: 4,
    };
    let decoded = DecodedMarkerHandoff {
        candidate_index: 0,
        id: 17,
        rotation: 2,
        hamming_distance: 1,
    };
    let rejected = RejectedCandidate {
        candidate_index: 1,
        reason: "decode rejected",
    };

    assert_eq!(candidate.quad, quad);
    assert_eq!(candidate.source_index, Some(2));
    assert_eq!(grid.grid_size, 4);
    assert_eq!(decoded.hamming_distance, 1);
    assert_eq!(rejected.reason, "decode rejected");
}

#[test]
fn aruco3_scheduling_helpers_are_explicit_and_deterministic() {
    assert_eq!(
        aruco3_segmentation_scale(Aruco3SegmentationConfig {
            image_width: 1280,
            image_height: 800,
            min_side_length_canonical_img: 32,
            min_marker_length_ratio_original_img_tau_i: 0.0,
        }),
        1.0
    );

    let scale = aruco3_segmentation_scale(Aruco3SegmentationConfig {
        image_width: 1280,
        image_height: 800,
        min_side_length_canonical_img: 32,
        min_marker_length_ratio_original_img_tau_i: 0.008,
    });
    assert!((scale - 0.75757575).abs() < 0.0001);

    let quad = ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 10, y: 0 },
            PointI { x: 10, y: 10 },
            PointI { x: 0, y: 10 },
        ],
    };
    assert_eq!(quad_manhattan_perimeter(&quad), 40);
    assert_eq!(
        aruco3_best_decode_level_by_width([1280, 640, 320], 160, 40, 128),
        1
    );
    assert_eq!(
        aruco3_best_decode_level_by_width([160, 80, 40], 160, 40, 128),
        0
    );
    assert_eq!(scale_coord_between_levels(5, 1280, 160), 40);
    assert_eq!(scale_coord_between_levels(-5, 1280, 160), -40);
}

#[test]
fn decoder_corrects_one_bit_when_allowed() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut grid = BitGrid::from_marker(dict, 3, 0).expect("grid");
    grid.bits[0] = !grid.bits[0];

    let decoded = QuadDecoder::new(dict).decode_bits(&grid).expect("decode");

    assert_eq!(decoded.id, 3);
    assert_eq!(decoded.hamming_distance, 1);
}

#[test]
fn decoder_rejects_when_correction_limit_is_too_low() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut grid = BitGrid::from_marker(dict, 3, 0).expect("grid");
    grid.bits[0] = !grid.bits[0];

    let err = QuadDecoder::new(dict)
        .max_correction_bits(0)
        .decode_bits(&grid)
        .expect_err("decode should reject");

    assert_eq!(
        err,
        DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        }
    );
}

#[test]
fn bit_grid_sampler_reads_quad_from_luma_frame() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 11, 0).expect("grid");
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .stride_padding(3)
    .build()
    .expect("frame");
    write_grid_to_frame(&mut frame, &grid);
    let quad = unit_quad_4x4();

    let sampled = BitGridSampler::new(BitGridSamplerConfig {
        marker_size: 4,
        threshold: 128,
        border_bits: 0,
        sample_mode: crate::BitGridSampleMode::Point,
    })
    .apply(BitGridSamplerArgs {
        frame: (&frame).into(),
        quad: &quad,
    })
    .expect("sample");

    assert_eq!(sampled.packed_bytes(), grid.packed_bytes());

    let packed = BitGridSampler::new(BitGridSamplerConfig {
        marker_size: 4,
        threshold: 128,
        border_bits: 0,
        sample_mode: crate::BitGridSampleMode::Point,
    })
    .sample_packed_bytes(BitGridSamplerArgs {
        frame: (&frame).into(),
        quad: &quad,
    })
    .expect("packed sample");
    assert_eq!(packed, grid.packed_bytes());
}

#[test]
fn quad_detection_decoder_returns_structured_detection() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 22, 2).expect("grid");
    let mut frame = FrameFixture::new(FixtureSize {
        width: 6,
        height: 6,
    })
    .build()
    .expect("frame");
    write_bordered_grid_to_frame(&mut frame, &grid, 1);
    let quad = unit_quad_6x6();
    let quads = ArucoQuads { items: vec![quad] };

    // One pixel per cell: the 3x3-mean default would blur neighbouring
    // cells, so decode with the explicit point policy.
    let detections = QuadDetectionDecoder::new_with_policy(
        dict,
        dict.max_correction_bits,
        crate::QuadDecodePolicy::POINT_128,
    )
    .apply(DecodeQuadsArgs {
        frame: (&frame).into(),
        quads: &quads,
    })
    .expect("decode")
    .clone();

    assert_eq!(
        detections.items,
        vec![ArucoDetection2d {
            id: 22,
            // Corners in marker order, so the rotation relative to them is 0.
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: crate::marker_order(quad.corners, 2),
            },
        }]
    );
}

#[test]
fn quad_detection_decoder_config_names_payload_only_sampling() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 11, 0).expect("grid");
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .stride_padding(3)
    .build()
    .expect("frame");
    write_grid_to_frame(&mut frame, &grid);
    let quads = ArucoQuads {
        items: vec![unit_quad_4x4()],
    };

    let detections = QuadDetectionDecoder::new_with_config(
        dict,
        QuadDetectionDecoderConfig {
            max_correction_bits: dict.max_correction_bits,
            sampler: BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 0,
                sample_mode: crate::BitGridSampleMode::Point,
            },
        },
    )
    .apply(DecodeQuadsArgs {
        frame: (&frame).into(),
        quads: &quads,
    })
    .expect("decode")
    .clone();

    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 11);
}

#[test]
fn quad_detection_decoder_clears_reused_output_when_candidate_rejects() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut grid = BitGrid::from_marker(dict, 22, 0).expect("grid");
    grid.bits[0] = !grid.bits[0];
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .stride_padding(2)
    .build()
    .expect("frame");
    write_grid_to_frame(&mut frame, &grid);
    let quads = ArucoQuads {
        items: vec![unit_quad_4x4()],
    };
    let mut output = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 99,
            rotation: 0,
            hamming_distance: 0,
            quad: unit_quad_4x4(),
        }],
    };

    QuadDetectionDecoder::new(dict, 0)
        .apply_into(
            DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut output,
        )
        .expect("decode into reused output");

    assert!(output.items.is_empty());
}

#[test]
fn tag_pose_estimator_consumes_detections_calibration_and_tag_size() {
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: [
                    PointI { x: 10, y: 20 },
                    PointI { x: 60, y: 20 },
                    PointI { x: 60, y: 70 },
                    PointI { x: 10, y: 70 },
                ],
            },
        }],
    };
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let mut estimator = TagPoseEstimator::new(1.0);

    let poses = estimator
        .apply(PoseArgs {
            detections: &detections,
            calibration: &calibration,
        })
        .expect("poses")
        .clone();

    assert_eq!(poses.items.len(), 1);
    assert_eq!(poses.items[0].id, 7);
    assert!((poses.items[0].translation[0] - 0.5).abs() < 1e-5);
    assert!((poses.items[0].translation[1] - 0.5).abs() < 1e-5);
    assert!((poses.items[0].translation[2] - 2.0).abs() < 1e-5);

    let projected =
        project_tag_corners(poses.items[0], calibration, 1.0).expect("projected corners");
    assert_eq!(projected, detections.items[0].quad);
}

#[test]
fn spatial_merge_can_reuse_quad_and_detection_outputs() {
    let quad_a = unit_quad_4x4();
    let quad_b = ArucoQuad {
        corners: [
            PointI { x: 1, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 4, y: 3 },
            PointI { x: 1, y: 3 },
        ],
    };
    let source_a = ArucoQuads {
        items: vec![quad_a],
    };
    let source_b = ArucoQuads {
        items: vec![quad_b],
    };
    let config = SpatialMergeConfig {
        center_dist_px: 2.0,
        min_area_ratio: 0.0,
        max_corner_dist_px: 0.0,
    };
    let owned_quads = ArucoQuads::merge_spatial(&[&source_a, &source_b], config);
    let mut reused_quads = ArucoQuads {
        items: Vec::with_capacity(4),
    };
    ArucoQuads::merge_spatial_into(&[&source_a, &source_b], config, &mut reused_quads);

    assert_eq!(reused_quads, owned_quads);
    assert!(reused_quads.items.capacity() >= 4);

    let detections_a = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 0,
            quad: quad_a,
        }],
    };
    let detections_b = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 8,
            rotation: 0,
            hamming_distance: 0,
            quad: quad_b,
        }],
    };
    let owned_detections = ArucoDetections::merge_spatial(&[&detections_a, &detections_b], config);
    let mut reused_detections = ArucoDetections {
        items: Vec::with_capacity(4),
    };
    ArucoDetections::merge_spatial_into(
        &[&detections_a, &detections_b],
        config,
        &mut reused_detections,
    );

    assert_eq!(reused_detections, owned_detections);
    assert!(reused_detections.items.capacity() >= 4);
}

#[test]
fn spatial_merge_can_reuse_side_scratch() {
    let mut source = ArucoQuads::default();
    for i in 0..8 {
        let x = i * 10;
        source.items.push(ArucoQuad {
            corners: [
                PointI { x, y: 0 },
                PointI { x: x + 3, y: 0 },
                PointI { x: x + 3, y: 3 },
                PointI { x, y: 3 },
            ],
        });
    }
    let config = SpatialMergeConfig {
        center_dist_px: 2.0,
        min_area_ratio: 0.0,
        max_corner_dist_px: 0.0,
    };
    let mut out = ArucoQuads::default();
    let mut scratch = SpatialMergeScratch::default();
    ArucoQuads::merge_spatial_with_scratch(&[&source], config, &mut out, &mut scratch);
    let centers_capacity = scratch.centers.capacity();
    let areas_capacity = scratch.areas.capacity();
    let grid_len = scratch.grid.len();
    let bucket_capacities: Vec<usize> = scratch.grid.values().map(Vec::capacity).collect();

    out.items.clear();
    ArucoQuads::merge_spatial_with_scratch(&[&source], config, &mut out, &mut scratch);

    assert_eq!(out.items, source.items);
    assert_eq!(scratch.centers.capacity(), centers_capacity);
    assert_eq!(scratch.areas.capacity(), areas_capacity);
    assert_eq!(scratch.grid.len(), grid_len);
    assert_eq!(
        scratch.grid.values().map(Vec::capacity).collect::<Vec<_>>(),
        bucket_capacities
    );
}

#[test]
fn merge_by_id_can_reuse_detection_output() {
    let small = unit_quad_4x4();
    let large = ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 5, y: 0 },
            PointI { x: 5, y: 5 },
            PointI { x: 0, y: 5 },
        ],
    };
    let source_a = ArucoDetections {
        items: vec![
            ArucoDetection2d {
                id: 8,
                rotation: 0,
                hamming_distance: 0,
                quad: small,
            },
            ArucoDetection2d {
                id: 3,
                rotation: 0,
                hamming_distance: 0,
                quad: small,
            },
        ],
    };
    let source_b = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 8,
            rotation: 0,
            hamming_distance: 0,
            quad: large,
        }],
    };

    let owned = ArucoDetections::merge_by_id(&[&source_a, &source_b]);
    let mut reused = ArucoDetections {
        items: Vec::with_capacity(8),
    };
    ArucoDetections::merge_by_id_into(&[&source_a, &source_b], &mut reused);

    assert_eq!(reused, owned);
    assert!(reused.items.capacity() >= 8);
    assert_eq!(
        reused
            .items
            .iter()
            .map(|detection| detection.id)
            .collect::<Vec<_>>(),
        vec![3, 8]
    );
    assert_eq!(reused.items[1].quad, large);
}

#[test]
fn aruco_empty_merge_filter_and_select_paths_clear_reused_outputs() {
    let mut reused_quads = ArucoQuads {
        items: vec![unit_quad_4x4()],
    };
    ArucoQuads::merge_spatial_into(
        &[],
        SpatialMergeConfig {
            center_dist_px: 2.0,
            min_area_ratio: 0.0,
            max_corner_dist_px: 0.0,
        },
        &mut reused_quads,
    );
    assert!(reused_quads.items.is_empty());

    let mut reused_detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 0,
            quad: unit_quad_4x4(),
        }],
    };
    ArucoDetections::merge_by_id_into(&[], &mut reused_detections);
    assert!(reused_detections.items.is_empty());

    reused_detections.items.push(ArucoDetection2d {
        id: 4,
        rotation: 0,
        hamming_distance: 0,
        quad: unit_quad_4x4(),
    });
    reused_detections.filter_ids(DetectionIdFilterConfig {
        min_id: Some(10),
        max_id: None,
    });
    assert!(reused_detections.items.is_empty());
    assert_eq!(
        reused_detections.select_one(DetectionSelectMode::Largest),
        None
    );

    reused_detections.items.push(ArucoDetection2d {
        id: 9,
        rotation: 0,
        hamming_distance: 0,
        quad: unit_quad_4x4(),
    });
    reused_detections.filter_area(DetectionAreaFilterConfig {
        min_area: 100.0,
        max_area: None,
        suppress_nested: false,
        nested_area_ratio_max: 0.0,
    });
    assert!(reused_detections.items.is_empty());
}

fn unit_quad_4x4() -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 3, y: 0 },
            PointI { x: 3, y: 3 },
            PointI { x: 0, y: 3 },
        ],
    }
}

fn unit_quad_6x6() -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: 0, y: 0 },
            PointI { x: 5, y: 0 },
            PointI { x: 5, y: 5 },
            PointI { x: 0, y: 5 },
        ],
    }
}

fn write_grid_to_frame(frame: &mut FrameLease, grid: &BitGrid) {
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..grid.size() as usize {
                row.data()[x] = if grid.bit(x, y) { 255 } else { 0 };
            }
        });
}

fn write_bordered_grid_to_frame(frame: &mut FrameLease, grid: &BitGrid, border: usize) {
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data().fill(0);
            let grid_y = y.checked_sub(border);
            let Some(grid_y) = grid_y else {
                return;
            };
            if grid_y >= grid.size() as usize {
                return;
            }
            for x in 0..grid.size() as usize {
                row.data()[x + border] = if grid.bit(x, grid_y) { 255 } else { 0 };
            }
        });
}

#[test]
fn project_tag_axes_f32_matches_f64_projection_across_pinhole_and_fisheye() {
    use eidos_calibration::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Point3,
        RodriguesVector, Se3Transform, Translation3, project_camera_point_checked,
        rodrigues_to_matrix, square_object_corners,
    };

    let side = 0.16f64;
    let axis_len = 0.08f32;
    let truth = Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: 0.22,
            y: -0.31,
            z: 0.18,
        }),
        translation: Translation3 {
            x: 0.14,
            y: -0.09,
            z: 1.25,
        },
    };
    let cameras = [
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        },
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
            distortion: DistortionCoefficients {
                k1: -0.25,
                k2: 0.09,
                p1: 0.0008,
                p2: -0.0005,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        },
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(430.0, 431.0, 641.5, 398.25),
            distortion: DistortionCoefficients {
                k1: -0.035,
                k2: 0.006,
                k3: -0.0021,
                k4: 0.0003,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Fisheye,
        },
    ];
    let obj_corners = square_object_corners(side);
    let r = truth.rotation.m;
    let t = truth.translation;
    for cal64 in cameras {
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let mut corners = [PointF { x: 0.0, y: 0.0 }; 4];
        for (dst, obj) in corners.iter_mut().zip(&obj_corners) {
            let cam_pt = Point3 {
                x: r[0][0] * obj.x + r[0][1] * obj.y + r[0][2] * obj.z + t.x,
                y: r[1][0] * obj.x + r[1][1] * obj.y + r[1][2] * obj.z + t.y,
                z: r[2][0] * obj.x + r[2][1] * obj.y + r[2][2] * obj.z + t.z,
            };
            let px = project_camera_point_checked(cam_pt, &cal64).expect("proj");
            *dst = PointF {
                x: px.u as f32,
                y: px.v as f32,
            };
        }
        let sol = estimate_tag_pose_solution_f32(7, corners, &cal32, side as f32).expect("sol");
        let pose = sol.best_tag_pose();
        let axes_from_sol = sol.project_axes(&cal32, axis_len).expect("axes sol");
        let axes_from_pose = project_tag_axes_f32(&pose, &cal32, axis_len).expect("axes pose");

        let axis_pts = [
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: f64::from(axis_len),
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: f64::from(axis_len),
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: f64::from(axis_len),
            },
        ];
        for (i, obj) in axis_pts.iter().enumerate() {
            let cam_pt = Point3 {
                x: r[0][0] * obj.x + r[0][1] * obj.y + r[0][2] * obj.z + t.x,
                y: r[1][0] * obj.x + r[1][1] * obj.y + r[1][2] * obj.z + t.y,
                z: r[2][0] * obj.x + r[2][1] * obj.y + r[2][2] * obj.z + t.z,
            };
            let want = project_camera_point_checked(cam_pt, &cal64).expect("want");
            assert!(
                (f64::from(axes_from_sol[i].0) - want.u).abs() < 0.05
                    && (f64::from(axes_from_sol[i].1) - want.v).abs() < 0.05,
                "sol axis {i} mismatch: got {:?}, want ({}, {})",
                axes_from_sol[i],
                want.u,
                want.v
            );
            assert!(
                (axes_from_pose[i].0 - axes_from_sol[i].0).abs() < 1e-3
                    && (axes_from_pose[i].1 - axes_from_sol[i].1).abs() < 1e-3,
                "pose vs sol axis {i} mismatch"
            );
        }

        let cube_from_sol = sol.project_cube(&cal32, side as f32).expect("cube sol");
        let cube_from_pose = project_tag_cube_f32(&pose, &cal32, side as f32).expect("cube pose");
        let half = side * 0.5;
        let cube_pts = [
            Point3 {
                x: -half,
                y: -half,
                z: 0.0,
            },
            Point3 {
                x: half,
                y: -half,
                z: 0.0,
            },
            Point3 {
                x: half,
                y: half,
                z: 0.0,
            },
            Point3 {
                x: -half,
                y: half,
                z: 0.0,
            },
            Point3 {
                x: -half,
                y: -half,
                z: -side,
            },
            Point3 {
                x: half,
                y: -half,
                z: -side,
            },
            Point3 {
                x: half,
                y: half,
                z: -side,
            },
            Point3 {
                x: -half,
                y: half,
                z: -side,
            },
        ];
        for (i, obj) in cube_pts.iter().enumerate() {
            let cam_pt = Point3 {
                x: r[0][0] * obj.x + r[0][1] * obj.y + r[0][2] * obj.z + t.x,
                y: r[1][0] * obj.x + r[1][1] * obj.y + r[1][2] * obj.z + t.y,
                z: r[2][0] * obj.x + r[2][1] * obj.y + r[2][2] * obj.z + t.z,
            };
            let want = project_camera_point_checked(cam_pt, &cal64).expect("want cube");
            assert!(
                (f64::from(cube_from_sol[i].0) - want.u).abs() < 0.08
                    && (f64::from(cube_from_sol[i].1) - want.v).abs() < 0.08,
                "sol cube vertex {i} mismatch: got {:?}, want ({}, {})",
                cube_from_sol[i],
                want.u,
                want.v
            );
            assert!(
                (cube_from_pose[i].0 - cube_from_sol[i].0).abs() < 1e-3
                    && (cube_from_pose[i].1 - cube_from_sol[i].1).abs() < 1e-3,
                "pose vs sol cube vertex {i} mismatch"
            );
        }
    }
}

#[test]
fn estimate_tag_poses_f32_with_executor_matches_serial_bit_for_bit() {
    use eidos_calibration::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Point3,
        RodriguesVector, Se3Transform, Translation3, project_camera_point_checked,
        rodrigues_to_matrix, square_object_corners,
    };

    struct WeightedSyncExecutor(&'static [u32]);
    impl eidos_core::BandExecutor for WeightedSyncExecutor {
        fn worker_count(&self) -> usize {
            self.0.len()
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            eidos_core::for_each_weighted_band(total_rows, self.0, f);
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            eidos_core::for_each_weighted_band_mut(total_rows, dst_stride, dst, self.0, f);
        }
    }

    let side = 0.16f64;
    let obj_corners = square_object_corners(side);
    let cal64 = CameraCalibration {
        intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
        distortion: DistortionCoefficients {
            k1: -0.22,
            k2: 0.08,
            p1: 0.0005,
            p2: -0.0004,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let cal32 = CameraCalibrationF32::from_calibration(&cal64);

    for count in [5usize, 20usize] {
        let mut detections = ArucoDetections::default();
        let mut refined = RefinedCorners::default();
        for i in 0..count {
            let fi = i as f64;
            let truth = Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.15 + 0.02 * (fi % 5.0),
                    y: -0.25 + 0.03 * (fi % 4.0),
                    z: 0.10 * (fi % 3.0),
                }),
                translation: Translation3 {
                    x: -0.35 + 0.04 * fi,
                    y: -0.15 + 0.02 * (fi % 7.0),
                    z: 1.1 + 0.08 * (fi % 6.0),
                },
            };
            let r = truth.rotation.m;
            let t = truth.translation;
            let mut corners = [PointF { x: 0.0, y: 0.0 }; 4];
            let mut int_corners = [PointI { x: 0, y: 0 }; 4];
            for k in 0..4 {
                let obj = obj_corners[k];
                let cam_pt = Point3 {
                    x: r[0][0] * obj.x + r[0][1] * obj.y + r[0][2] * obj.z + t.x,
                    y: r[1][0] * obj.x + r[1][1] * obj.y + r[1][2] * obj.z + t.y,
                    z: r[2][0] * obj.x + r[2][1] * obj.y + r[2][2] * obj.z + t.z,
                };
                let px = project_camera_point_checked(cam_pt, &cal64).expect("proj");
                corners[k] = PointF {
                    x: px.u as f32,
                    y: px.v as f32,
                };
                int_corners[k] = PointI {
                    x: px.u.round() as i32,
                    y: px.v.round() as i32,
                };
            }
            detections.items.push(ArucoDetection2d {
                id: i as u32,
                rotation: 0,
                hamming_distance: 0,
                quad: ArucoQuad {
                    corners: int_corners,
                },
            });
            refined.items.push(RefinedQuad {
                corners,
                refined: true,
            });
        }

        let mut serial = Vec::new();
        estimate_tag_poses_f32_with_executor(
            &detections,
            Some(&refined),
            &cal32,
            side as f32,
            &eidos_core::InlineExecutor,
            &mut serial,
        )
        .expect("serial");
        assert_eq!(serial.len(), count);
        for (i, sol) in serial.iter().enumerate() {
            let direct = estimate_tag_pose_solution_f32(
                detections.items[i].id,
                refined.items[i].corners,
                &cal32,
                side as f32,
            )
            .expect("direct");
            assert_eq!(*sol, direct, "prepared vs direct mismatch at {i}");
        }

        for weights in [&[1u32, 1][..], &[5, 3, 1][..]] {
            let exec = WeightedSyncExecutor(weights);
            let mut parallel = Vec::new();
            estimate_tag_poses_f32_with_executor(
                &detections,
                Some(&refined),
                &cal32,
                side as f32,
                &exec,
                &mut parallel,
            )
            .expect("parallel");
            assert_eq!(
                parallel, serial,
                "parallel pose batch mismatch for count={count}, weights={weights:?}"
            );
        }
    }
}
