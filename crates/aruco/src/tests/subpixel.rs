//! Sub-pixel corners through rescale, decode, validation and refinement.

use super::decode_policy::MarkerFixture;
use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid, CornerRefineArgs,
    CornerRefineCornersArgs, CornerRefineQuadsArgs, CornerRefiner, DecodeQuadsArgs,
    DecodeSubpixelQuadsArgs, MarkerValidateArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, PointF, PointI, QuadDecodePolicy,
    QuadDetectionDecoder, RefinedCorners, RefinedQuad, SUBPIXEL_QUAD_EDGE_OFFSET,
    ValidatedDetections, dictionary, rescale_quads_subpixel,
};

fn square(lo: i32, hi: i32) -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x: lo, y: lo },
            PointI { x: hi, y: lo },
            PointI { x: hi, y: hi },
            PointI { x: lo, y: hi },
        ],
    }
}

fn as_subpixel(quads: &ArucoQuads) -> RefinedCorners {
    RefinedCorners {
        items: quads.items.iter().map(RefinedQuad::unrefined).collect(),
    }
}

#[test]
fn rescale_maps_pixel_centres_and_grows_the_outline() {
    // Outermost foreground pixels 10..=19 of a half-size level: the region
    // spans 9.5..19.5 there, so 19.5..39.5 on the full frame.
    let quads = ArucoQuads {
        items: vec![square(10, 19)],
    };
    let mut out = RefinedCorners::default();
    rescale_quads_subpixel(&quads, (64, 48), (128, 96), 0.5, &mut out);
    let corners = out.items[0].corners;
    let expect = [(19.5, 19.5), (39.5, 19.5), (39.5, 39.5), (19.5, 39.5)];
    for (corner, (x, y)) in corners.iter().zip(expect) {
        assert!(
            (corner.x - x).abs() < 1e-4 && (corner.y - y).abs() < 1e-4,
            "{corners:?}"
        );
    }
    assert!(!out.items[0].refined);

    // Either winding grows outward; offset 0 on the same level only maps.
    let mut reversed = quads.clone();
    reversed.items[0].corners.reverse();
    rescale_quads_subpixel(&reversed, (64, 48), (128, 96), 0.5, &mut out);
    assert!((out.items[0].corners[3].x - 19.5).abs() < 1e-4);
    rescale_quads_subpixel(&quads, (64, 48), (64, 48), 0.0, &mut out);
    assert_eq!(out.items[0].corners[0], PointF { x: 10.0, y: 10.0 });
}

#[test]
fn integer_corners_decode_validate_and_refine_as_the_integer_stages() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 7, 1).expect("grid");
    let fixture = MarkerFixture::default();
    let frame = fixture.build(&grid);
    let quads = ArucoQuads {
        items: vec![fixture.quad(&grid), square(2, 9)],
    };
    let subpixel = as_subpixel(&quads);

    let mut decoder = QuadDetectionDecoder::new_with_policy(
        dict,
        dict.max_correction_bits,
        QuadDecodePolicy {
            validation: None,
            ..QuadDecodePolicy::default()
        },
    );
    let mut integer = ArucoDetections::default();
    decoder
        .apply_into(
            DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut integer,
        )
        .expect("decode");
    let mut decoded = ArucoDetections::default();
    let mut corners = RefinedCorners::default();
    decoder
        .apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame: (&frame).into(),
                quads: &subpixel,
            },
            &mut decoded,
            &mut corners,
        )
        .expect("subpixel decode");
    assert_eq!(decoded, integer);
    assert_eq!(decoded.items.len(), 1);
    assert_eq!(decoded.items[0].id, 7);
    // The sub-pixel corners are reordered with the integer quad, into
    // marker order (the grid is drawn at rotation 1).
    assert_eq!(
        corners.items,
        vec![RefinedQuad::unrefined(&ArucoQuad {
            corners: crate::marker_order(quads.items[0].corners, 1),
        })]
    );
    assert_eq!(
        corners.items[0],
        RefinedQuad::unrefined(&decoded.items[0].quad)
    );

    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
    let mut expected = ValidatedDetections::default();
    validator
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &decoded,
            },
            &mut expected,
        )
        .expect("validate");
    let mut validated = ValidatedDetections::default();
    let mut kept_corners = RefinedCorners::default();
    validator
        .apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame: (&frame).into(),
                detections: &decoded,
                corners: &corners,
            },
            &mut validated,
            &mut kept_corners,
        )
        .expect("subpixel validate");
    assert_eq!(validated, expected);
    assert_eq!(kept_corners.items.len(), validated.kept.items.len());
    assert!(
        validator
            .apply_subpixel_into(
                MarkerValidateSubpixelArgs {
                    frame: (&frame).into(),
                    detections: &decoded,
                    corners: &RefinedCorners::default(),
                },
                &mut validated,
                &mut kept_corners,
            )
            .is_err(),
        "one corner set per detection"
    );

    let mut refiner = CornerRefiner::default();
    let mut expected_refined = RefinedCorners::default();
    refiner
        .apply_into(
            CornerRefineArgs {
                frame: (&frame).into(),
                detections: &decoded,
            },
            &mut expected_refined,
        )
        .expect("refine");
    let mut refined = RefinedCorners::default();
    refiner
        .apply_corners_into(
            CornerRefineCornersArgs {
                frame: (&frame).into(),
                corners: &corners,
            },
            &mut refined,
        )
        .expect("refine corners");
    assert_eq!(refined, expected_refined);
    assert!(refined.items[0].refined);
}

#[test]
fn subpixel_corners_from_a_half_size_search_decode_a_small_marker() {
    // A 36h11 marker of 4 px cells: the integer half-size quad scaled x2 sits
    // about 1.5 px inside the marker, the sub-pixel one on its outline.
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let grid = BitGrid::from_marker(dict, 9, 0).expect("grid");
    let fixture = MarkerFixture {
        cell: 4,
        quiet: 12,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    // Outermost marker pixels 12..=43 on the frame; 6..=21 on the half level.
    let level = ArucoQuads {
        items: vec![square(6, 21)],
    };
    let mut subpixel = RefinedCorners::default();
    rescale_quads_subpixel(
        &level,
        (34, 34),
        (68, 68),
        SUBPIXEL_QUAD_EDGE_OFFSET,
        &mut subpixel,
    );
    let outline = subpixel.items[0].corners;
    assert!((outline[0].x - 11.5).abs() < 1e-4 && (outline[2].x - 43.5).abs() < 1e-4);

    let mut decoder = QuadDetectionDecoder::new(dict, dict.max_correction_bits);
    let mut detections = ArucoDetections::default();
    let mut corners = RefinedCorners::default();
    decoder
        .apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame: (&frame).into(),
                quads: &subpixel,
            },
            &mut detections,
            &mut corners,
        )
        .expect("decode");
    assert_eq!(detections.items.len(), 1);
    assert_eq!(detections.items[0].id, 9);
    assert_eq!(detections.items[0].hamming_distance, 0);
    // The reported integer quad is the rounded sub-pixel one.
    assert_eq!(detections.items[0].quad.corners[2], PointI { x: 44, y: 44 });
}

#[test]
fn weak_decodes_are_refined_and_decoded_again() {
    // Corners two pixels inside a 36h11 marker of 4 px cells read several
    // bits wrong; refinement finds the outline and the code decodes exactly.
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let grid = BitGrid::from_marker(dict, 31, 2).expect("grid");
    let fixture = MarkerFixture {
        cell: 4,
        quiet: 16,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let lo = fixture.quiet as i32 + 2;
    let hi = (fixture.quiet + fixture.side(&grid)) as i32 - 3;
    let quads = ArucoQuads {
        items: vec![ArucoQuad {
            corners: [
                PointI { x: lo, y: lo + 1 },
                PointI { x: hi, y: lo },
                PointI { x: hi - 1, y: hi },
                PointI { x: lo, y: hi },
            ],
        }],
    };
    let policy = QuadDecodePolicy {
        validation: None,
        ..QuadDecodePolicy::default()
    };
    let decode = |refine_weak: bool| {
        let mut decoder = QuadDetectionDecoder::new_with_policy(
            dict,
            dict.max_correction_bits,
            QuadDecodePolicy {
                refine_weak,
                ..policy
            },
        );
        let mut detections = ArucoDetections::default();
        decoder
            .apply_into(
                DecodeQuadsArgs {
                    frame: (&frame).into(),
                    quads: &quads,
                },
                &mut detections,
            )
            .expect("decode");
        (detections, decoder.last_report())
    };
    let (plain, plain_report) = decode(false);
    let (refined, report) = decode(true);
    assert_eq!(plain_report.weak_refine_count, 0);
    assert!(
        plain.items.is_empty() || plain.items[0].hamming_distance > 3,
        "the shrunken quad should decode weakly: {plain:?}"
    );
    assert_eq!(report.weak_refine_count, 1, "{plain:?} {report:?}");
    assert_eq!(report.weak_refine_improved_count, 1, "{refined:?}");
    assert_eq!(refined.items.len(), 1);
    assert_eq!(refined.items[0].id, 31);
    assert_eq!(refined.items[0].hamming_distance, 0);
}

#[test]
fn small_16h5_quads_retry_with_refined_corners() {
    // A 16h5 marker of 3 px cells, its quad a pixel inside the outline:
    // 16h5 corrects no bits, so the first read fails; the nearest code is a
    // few bits away, so the quad is refined and read again. Without the
    // refine, the near miss is read again with perspective cells, which on
    // cells under 3 px are point samples at the cell centres: they read it.
    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dict, 6, 1).expect("grid");
    let fixture = MarkerFixture {
        cell: 3,
        quiet: 12,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let lo = fixture.quiet as i32 + 1;
    let hi = (fixture.quiet + fixture.side(&grid)) as i32 - 2;
    let quads = ArucoQuads {
        items: vec![ArucoQuad {
            corners: [
                PointI { x: lo, y: lo },
                PointI { x: hi, y: lo },
                PointI { x: hi, y: hi },
                PointI { x: lo, y: hi },
            ],
        }],
    };
    let decode = |refine_weak: bool| {
        let mut decoder = QuadDetectionDecoder::new_with_policy(
            dict,
            dict.max_correction_bits,
            QuadDecodePolicy {
                validation: None,
                refine_weak,
                ..QuadDecodePolicy::default()
            },
        );
        let mut detections = ArucoDetections::default();
        decoder
            .apply_into(
                DecodeQuadsArgs {
                    frame: (&frame).into(),
                    quads: &quads,
                },
                &mut detections,
            )
            .expect("decode");
        (detections, decoder.last_report())
    };
    let (plain, report) = decode(false);
    assert_eq!(report.weak_refine_count, 0, "{report:?}");
    assert_eq!(plain.items.len(), 1, "{plain:?}");
    assert_eq!(plain.items[0].id, 6);
    let (refined, report) = decode(true);
    assert_eq!(report.weak_refine_count, 1, "{report:?}");
    assert_eq!(refined.items.len(), 1, "{report:?}");
    assert_eq!(refined.items[0].id, 6);
    assert_eq!(refined.items[0].hamming_distance, 0);
}

#[test]
fn quad_refinement_from_corners_matches_refinement_from_quads() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 3, 0).expect("grid");
    let fixture = MarkerFixture::default();
    let frame = fixture.build(&grid);
    let quads = ArucoQuads {
        items: vec![fixture.quad(&grid)],
    };
    let mut refiner = CornerRefiner::default();
    let mut from_quads = RefinedCorners::default();
    refiner
        .apply_quads_into(
            CornerRefineQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut from_quads,
        )
        .expect("refine quads");
    let mut from_corners = RefinedCorners::default();
    refiner
        .apply_corners_into(
            CornerRefineCornersArgs {
                frame: (&frame).into(),
                corners: &as_subpixel(&quads),
            },
            &mut from_corners,
        )
        .expect("refine corners");
    assert_eq!(from_corners, from_quads);
}
