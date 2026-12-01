use super::corner_refine::thread_allocations;
use super::decode_policy::MarkerFixture;
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs,
    ArucoMaskPrepConfig, ArucoQuad, ArucoQuads, BitGrid, BitGridSampleMode, BitGridSamplerConfig,
    CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig, DecodeQuadsArgs,
    MarkerRejectReason, MarkerValidateArgs, MarkerValidationConfig, MarkerValidator, PointI,
    QuadDetectionDecoder, QuadDetectionDecoderConfig, ValidatedDetections, dictionary,
    scale_coord_between_levels,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MaskFrame, MediaFormat,
    Resolution,
};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

/// A 256x192 crop of a live 1280x800 OV9782 frame of an empty scene (a
/// ceiling and a monitor showing a desktop UI), taken at (0, 144). A small
/// dark UI widget near (90, 242) decodes as 4x4_50 marker 17 with a
/// best-of-thresholds decode and no validation; OpenCV's default detector
/// finds nothing in the frame.
const MONITOR_UI_NEGATIVE: &[u8] =
    include_bytes!("../../../../testing/aruco_negatives/ov9782-monitor-ui-negative.pgm");
const CROP_ORIGIN: (usize, usize) = (0, 144);
const FRAME_SIZE: (usize, usize) = (1280, 800);

/// The negative crop back in place on a flat 1280x800 frame, so
/// frame-relative gates see the original geometry.
fn monitor_ui_negative_frame(width: usize, height: usize, scale: usize) -> FrameLease {
    let (header, pixels) = split_pgm(MONITOR_UI_NEGATIVE);
    let (crop_w, crop_h) = header;
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("frame");
    let (x0, y0) = (CROP_ORIGIN.0 / scale, CROP_ORIGIN.1 / scale);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let Some(cy) = y.checked_sub(y0).filter(|cy| *cy < crop_h / scale) else {
                return;
            };
            let data = row.data();
            for cx in 0..crop_w / scale {
                // 2x2 box average when building the half-size plane.
                let mut sum = 0u32;
                for dy in 0..scale {
                    for dx in 0..scale {
                        sum += u32::from(pixels[(cy * scale + dy) * crop_w + cx * scale + dx]);
                    }
                }
                let count = (scale * scale) as u32;
                data[x0 + cx] = ((sum + count / 2) / count) as u8;
            }
        });
    frame
}

fn split_pgm(bytes: &[u8]) -> ((usize, usize), &[u8]) {
    let text = std::str::from_utf8(&bytes[..16]).expect("ascii header");
    let mut fields = text.split_ascii_whitespace();
    assert_eq!(fields.next(), Some("P5"));
    let width: usize = fields.next().expect("width").parse().expect("width");
    let height: usize = fields.next().expect("height").parse().expect("height");
    let pixels = &bytes[bytes.len() - width * height..];
    ((width, height), pixels)
}

fn widget_quad() -> ArucoQuad {
    ArucoQuad {
        corners: [(92, 238), (86, 240), (88, 246), (94, 242)].map(|(x, y)| PointI { x, y }),
    }
}

fn best_hamming_decoder(validation: Option<MarkerValidationConfig>) -> QuadDetectionDecoder {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    QuadDetectionDecoder::new_with_config(
        dict,
        QuadDetectionDecoderConfig {
            max_correction_bits: dict.max_correction_bits,
            sampler: BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode: BitGridSampleMode::Mean3x3BestHamming,
            },
        },
    )
    .with_validation(validation)
}

#[test]
fn monitor_ui_widget_decodes_without_validation_and_is_rejected_with_it() {
    let frame = monitor_ui_negative_frame(FRAME_SIZE.0, FRAME_SIZE.1, 1);
    let quads = ArucoQuads {
        items: vec![widget_quad()],
    };
    let mut unvalidated = best_hamming_decoder(None);
    let decoded = unvalidated
        .apply(DecodeQuadsArgs {
            frame: (&frame).into(),
            quads: &quads,
        })
        .expect("decode")
        .clone();
    assert_eq!(decoded.items.len(), 1, "the fixture must still bite");
    assert_eq!(decoded.items[0].id, 17);

    let mut validated_decoder = best_hamming_decoder(Some(MarkerValidationConfig::DEFAULT));
    let kept = validated_decoder
        .apply(DecodeQuadsArgs {
            frame: (&frame).into(),
            quads: &quads,
        })
        .expect("decode");
    assert!(kept.items.is_empty());
    assert_eq!(validated_decoder.last_report().validation_reject_count, 1);

    let mut validator = MarkerValidator::new(
        dictionary(ArucoDictionaryKind::Aruco4x4_50),
        MarkerValidationConfig::DEFAULT,
    );
    let mut out = ValidatedDetections::default();
    validator
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &decoded,
            },
            &mut out,
        )
        .expect("validate");
    assert!(out.kept.items.is_empty());
    assert_eq!(out.rejected.len(), 1);
    assert_eq!(out.rejected[0].index, 0);
    assert_eq!(
        out.rejected[0].reason,
        MarkerRejectReason::PerimeterTooSmall
    );

    // The photometric gates reject it on their own as well.
    let photometric_only = MarkerValidationConfig {
        require_convex: false,
        min_perimeter_permille: 0,
        min_corner_distance_permille: 0,
        min_distance_to_border: 0,
        error_correction_percent: 100,
        ..MarkerValidationConfig::DEFAULT
    };
    let mut validator = MarkerValidator::new(
        dictionary(ArucoDictionaryKind::Aruco4x4_50),
        photometric_only,
    );
    validator
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &decoded,
            },
            &mut out,
        )
        .expect("validate");
    assert_eq!(out.rejected.len(), 1);
    assert_eq!(out.rejected[0].reason, MarkerRejectReason::PayloadMismatch);
}

#[test]
fn default_staged_pipeline_finds_nothing_on_the_monitor_ui_negative() {
    let (full_w, full_h) = FRAME_SIZE;
    let (half_w, half_h) = (full_w / 2, full_h / 2);
    let full = monitor_ui_negative_frame(full_w, full_h, 1);
    let half = monitor_ui_negative_frame(half_w, half_h, 2);
    let mask_format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(half_w as u32, half_h as u32).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let mut mask = MaskFrame::from_frame_unchecked(
        eidos_core::allocate_host_frame(mask_format, 0, None, None).expect("mask"),
    );
    ArucoMaskPrep::new(ArucoMaskPrepConfig::default())
        .apply(ArucoMaskPrepArgs {
            src: (&half).into(),
            dst: &mut mask,
        })
        .expect("mask prep");
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let (low, _) = finder
        .apply(CandidateQuadFinderArgs { mask: &mask })
        .expect("quads");
    let mut scaled = low.clone();
    for quad in &mut scaled.items {
        for corner in &mut quad.corners {
            corner.x = scale_coord_between_levels(corner.x, full_w, half_w);
            corner.y = scale_coord_between_levels(corner.y, full_h, half_h);
        }
    }
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut detections = ArucoDetections::default();
    QuadDetectionDecoder::new(dict, dict.max_correction_bits)
        .apply_into(
            DecodeQuadsArgs {
                frame: (&full).into(),
                quads: &scaled,
            },
            &mut detections,
        )
        .expect("decode");
    assert!(detections.items.is_empty(), "{:?}", detections.items);
}

fn detection(id: u32, hamming_distance: u8, corners: [(i32, i32); 4]) -> ArucoDetection2d {
    ArucoDetection2d {
        id,
        rotation: 0,
        hamming_distance,
        quad: ArucoQuad {
            corners: corners.map(|(x, y)| PointI { x, y }),
        },
    }
}

#[test]
fn validator_names_each_gate_and_keeps_good_markers_in_order() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 9, 0).expect("grid");
    let fixture = MarkerFixture {
        cell: 12,
        quiet: 200,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let good = ArucoDetection2d {
        id: 9,
        rotation: 0,
        hamming_distance: 0,
        quad: fixture.quad(&grid),
    };
    let (lo, hi) = (200, 200 + fixture.side(&grid) as i32 - 1);
    let detections = ArucoDetections {
        items: vec![
            good,
            detection(9, 0, [(lo, lo), (hi, lo), (lo, hi), (hi, hi)]),
            detection(9, 0, [(30, 30), (33, 30), (33, 33), (30, 33)]),
            detection(9, 0, [(1, lo), (hi, lo), (hi, hi), (lo, hi)]),
            ArucoDetection2d {
                hamming_distance: 1,
                ..good
            },
            ArucoDetection2d { id: 10, ..good },
            good,
        ],
    };
    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
    let mut out = ValidatedDetections::default();
    validator
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &detections,
            },
            &mut out,
        )
        .expect("validate");
    assert_eq!(out.kept.items, vec![good, good]);
    let reasons: Vec<(usize, MarkerRejectReason)> = out
        .rejected
        .iter()
        .map(|rejected| (rejected.index, rejected.reason))
        .collect();
    assert_eq!(
        reasons,
        vec![
            (1, MarkerRejectReason::NotConvex),
            (2, MarkerRejectReason::PerimeterTooSmall),
            // A border candidate is judged by its grid, not the margin gate:
            // its ring reads the quiet background.
            (3, MarkerRejectReason::BorderNotDark),
            (4, MarkerRejectReason::TooManyCorrections),
            (5, MarkerRejectReason::PayloadMismatch),
        ]
    );

    // One correction bit is allowed again at 100 % of 4x4_50's budget.
    let lenient = MarkerValidationConfig {
        error_correction_percent: 100,
        ..MarkerValidationConfig::DEFAULT
    };
    MarkerValidator::new(dict, lenient)
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &ArucoDetections {
                    items: vec![detections.items[4]],
                },
            },
            &mut out,
        )
        .expect("validate");
    assert_eq!(out.kept.items.len(), 1);
}

#[test]
fn steady_state_validation_does_not_allocate() {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, 9, 0).expect("grid");
    let fixture = MarkerFixture::default();
    let frame = fixture.build(&grid);
    let good = ArucoDetection2d {
        id: 9,
        rotation: 0,
        hamming_distance: 0,
        quad: fixture.quad(&grid),
    };
    let detections = ArucoDetections {
        items: vec![good, ArucoDetection2d { id: 10, ..good }, good],
    };
    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
    let mut out = ValidatedDetections::default();
    let mut run = |out: &mut ValidatedDetections| {
        validator
            .apply_into(
                MarkerValidateArgs {
                    frame: (&frame).into(),
                    detections: &detections,
                },
                out,
            )
            .expect("validate");
    };
    run(&mut out);
    let before = thread_allocations();
    for _ in 0..4 {
        run(&mut out);
    }
    assert_eq!(thread_allocations(), before);
    assert_eq!(out.kept.items.len(), 2);
    assert_eq!(out.rejected.len(), 1);
}

#[test]
fn small_dim_cells_pass_on_their_centres_when_their_3x3_means_blur() {
    // A dim 16h5 marker of 2 px cells (grey 150 against 185): each cell's 3x3
    // mean reaches into its neighbours, which halves the class contrast under
    // the 20 the validator asks for; read at the cells' centres the marker
    // clears it.
    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dict, 6, 0).expect("grid");
    let fixture = MarkerFixture {
        cell: 2,
        quiet: 8,
        background: 185,
        border: 150,
        dark: 150,
        bright: 185,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 6,
            rotation: 0,
            hamming_distance: 0,
            quad: fixture.quad(&grid),
        }],
    };
    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
    let mut out = ValidatedDetections::default();
    validator
        .apply_into(
            MarkerValidateArgs {
                frame: (&frame).into(),
                detections: &detections,
            },
            &mut out,
        )
        .expect("validate");
    assert_eq!(out.kept.items, detections.items, "{:?}", out.rejected);
}

/// A quad inside a marker, smaller than its outline by more than an eighth
/// and at least an eighth of its side, read with more corrections, is a
/// reading of the marker's cells; an outline of about the same side, a
/// whole small marker inside a much larger quad, a quad outside, or one
/// the enclosing detection does not beat on corrections is not.
#[test]
fn a_smaller_noisier_reading_inside_a_marker_is_nested() {
    use crate::{PointF, is_nested_read};
    let square = |x: f32, y: f32, side: f32| {
        [
            PointF { x, y },
            PointF { x: x + side, y },
            PointF {
                x: x + side,
                y: y + side,
            },
            PointF { x, y: y + side },
        ]
    };
    let read = |id: u32, hamming_distance: u8| ArucoDetection2d {
        id,
        rotation: 0,
        hamming_distance,
        quad: ArucoQuad {
            corners: [PointI { x: 0, y: 0 }; 4],
        },
    };
    let outer = square(100.0, 100.0, 80.0);
    let (marker, inner) = (read(3, 0), read(9, 6));
    assert!(is_nested_read(
        &inner,
        &square(120.0, 110.0, 30.0),
        &marker,
        &outer
    ));
    assert!(
        !is_nested_read(&inner, &square(102.0, 102.0, 76.0), &marker, &outer),
        "another outline of the marker"
    );
    assert!(
        !is_nested_read(&inner, &square(130.0, 130.0, 8.0), &marker, &outer),
        "under one cell of the outer grid"
    );
    assert!(
        !is_nested_read(&inner, &square(200.0, 110.0, 30.0), &marker, &outer),
        "outside"
    );
    assert!(
        !is_nested_read(&read(9, 0), &square(120.0, 110.0, 30.0), &marker, &outer),
        "no more corrections than the marker"
    );
    assert!(
        !is_nested_read(&marker, &outer, &inner, &square(120.0, 110.0, 30.0)),
        "the marker is not inside its cell"
    );
}

/// The geometry gate takes exact differences, cross products and squared
/// sides: a convex quad spanning the `i32` range passes, and a bow tie
/// across it is still not convex.
#[test]
fn geometry_gate_takes_exact_sides_across_the_i32_range() {
    use crate::decode::validate::check_geometry;
    let quad = |corners: [(i32, i32); 4]| ArucoQuad {
        corners: corners.map(|(x, y)| PointI { x, y }),
    };
    let (lo, hi) = (i32::MIN, i32::MAX);
    let config = MarkerValidationConfig::default();
    assert_eq!(
        check_geometry(
            &quad([(lo, lo), (hi, lo), (hi, hi), (lo, hi)]),
            (640, 480),
            config
        ),
        Ok(())
    );
    assert_eq!(
        check_geometry(
            &quad([(lo, lo), (hi, hi), (hi, lo), (lo, hi)]),
            (640, 480),
            config
        ),
        Err(MarkerRejectReason::NotConvex)
    );
}
