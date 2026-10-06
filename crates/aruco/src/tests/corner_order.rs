//! Corner order: every detection starts at the marker's own top-left corner
//! and runs clockwise on screen, whatever the marker's rotation in the
//! image, the candidate quad's start corner and winding, and the path the
//! corners took (integer, sub-pixel, weak-decode refinement, validation,
//! refinement, the hull fallback of the quad search).

use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    ArucoQuad, ArucoQuads, BitGrid, CandidateQuadFinder, CandidateQuadFinderConfig,
    CornerRefineArgs, CornerRefineCornersArgs, CornerRefiner, DecodeQuadsArgs,
    DecodeSubpixelQuadsArgs, MarkerValidateArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, PointF, PointI, QuadDecodePolicy,
    QuadDetectionDecoder, RefinedCorners, RefinedQuad, SUBPIXEL_QUAD_EDGE_OFFSET,
    ValidatedDetections, clockwise_corners, clockwise_quad, dictionary, marker_order,
    quad_signed_area2, rescale_quads_subpixel,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

const SIZE: u32 = 200;

/// A marker drawn with 4x4 supersampling, rotated `degrees` clockwise on
/// screen about the frame centre, with a white quiet zone on a grey
/// background, and an optional bright notch cut into the middle of its top
/// edge (clutter that breaks the outline).
struct RotatedMarker {
    kind: ArucoDictionaryKind,
    id: u32,
    cell: f32,
    degrees: f32,
    notch: bool,
}

impl RotatedMarker {
    fn new(kind: ArucoDictionaryKind, id: u32, degrees: f32) -> Self {
        Self {
            kind,
            id,
            cell: 7.0,
            degrees,
            notch: false,
        }
    }

    fn cells(&self) -> usize {
        usize::from(dictionary(self.kind).marker_size) + 2
    }

    fn side(&self) -> f32 {
        self.cells() as f32 * self.cell
    }

    /// Marker-space point (origin at the marker's top-left corner, `x` along
    /// its top edge) to image coordinates (pixel centres at integers).
    fn to_image(&self, u: f32, v: f32) -> PointF {
        let (s, c) = self.degrees.to_radians().sin_cos();
        let half = self.side() / 2.0;
        let (du, dv) = (u - half, v - half);
        let centre = SIZE as f32 / 2.0;
        PointF {
            x: centre + c * du - s * dv,
            y: centre + s * du + c * dv,
        }
    }

    fn to_marker(&self, x: f32, y: f32) -> (f32, f32) {
        let (s, c) = self.degrees.to_radians().sin_cos();
        let half = self.side() / 2.0;
        let centre = SIZE as f32 / 2.0;
        let (dx, dy) = (x - centre, y - centre);
        (c * dx + s * dy + half, -s * dx + c * dy + half)
    }

    /// The marker's outer corners in marker order: top-left, top-right,
    /// bottom-right, bottom-left of the code as the dictionary draws it.
    fn truth(&self) -> [PointF; 4] {
        let side = self.side();
        [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)].map(|(u, v)| self.to_image(u, v))
    }

    fn value(&self, grid: &BitGrid, u: f32, v: f32) -> f32 {
        let cells = self.cells();
        let side = self.side();
        if u < 0.0 || v < 0.0 || u >= side || v >= side {
            let quiet = 2.0 * self.cell;
            let inside_quiet = u > -quiet && v > -quiet && u < side + quiet && v < side + quiet;
            return if inside_quiet { 235.0 } else { 170.0 };
        }
        if self.notch {
            // A bright wedge cut 1.8 cells deep into the middle of the top
            // edge, 1.6 cells wide there: deeper than Douglas-Peucker's
            // tolerance (5 % of the perimeter, 1.6 cells), narrow enough to
            // spoil only a couple of cells.
            let depth = (1.8 - (u - side / 2.0).abs() / self.cell * 2.25) * self.cell;
            if v < depth {
                return 235.0;
            }
        }
        let (cx, cy) = ((u / self.cell) as usize, (v / self.cell) as usize);
        let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
        if !border && grid.bit(cx - 1, cy - 1) {
            235.0
        } else {
            20.0
        }
    }

    fn frame(&self) -> FrameLease {
        let grid = BitGrid::from_marker(dictionary(self.kind), self.id, 0).expect("marker grid");
        let mut frame = FrameFixture::new(FixtureSize {
            width: SIZE,
            height: SIZE,
        })
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data()[..SIZE as usize].iter_mut().enumerate() {
                    let mut sum = 0.0;
                    for sy in 0..4 {
                        for sx in 0..4 {
                            let px = x as f32 + (sx as f32 + 0.5) / 4.0 - 0.5;
                            let py = y as f32 + (sy as f32 + 0.5) / 4.0 - 0.5;
                            let (u, v) = self.to_marker(px, py);
                            sum += self.value(&grid, u, v);
                        }
                    }
                    *value = (sum / 16.0).round() as u8;
                }
            });
        frame
    }
}

const ANGLES: [f32; 12] = [
    0.0, 90.0, 180.0, 270.0, 7.0, 31.0, 45.0, 62.0, 133.0, 199.0, 250.0, 318.0,
];

fn rounded(corners: [PointF; 4]) -> ArucoQuad {
    ArucoQuad {
        corners: corners.map(|p| PointI {
            x: p.x.round() as i32,
            y: p.y.round() as i32,
        }),
    }
}

fn f32_corners(quad: &ArucoQuad) -> [PointF; 4] {
    quad.corners.map(|p| PointF {
        x: p.x as f32,
        y: p.y as f32,
    })
}

/// `corners` start at `start` and run the other way when `mirror`.
fn permuted<T: Copy>(corners: [T; 4], start: usize, mirror: bool) -> [T; 4] {
    let shifted = [0, 1, 2, 3].map(|i| corners[(start + i) % 4]);
    if mirror {
        [shifted[0], shifted[3], shifted[2], shifted[1]]
    } else {
        shifted
    }
}

/// `corners[i]` lies within `tolerance` pixels of `truth[i]` for every `i`.
#[track_caller]
fn assert_marker_order(corners: [PointF; 4], truth: [PointF; 4], tolerance: f32, what: &str) {
    for (i, (corner, expected)) in corners.iter().zip(truth).enumerate() {
        let distance = (corner.x - expected.x).hypot(corner.y - expected.y);
        assert!(
            distance <= tolerance,
            "{what}: corner {i} at {corner:?}, the marker's corner {i} is at {expected:?} \
             (all: {corners:?}, truth {truth:?})"
        );
    }
    assert!(quad_signed_area2(corners) > 0.0, "{what}: not clockwise");
}

fn mask_for(frame: &FrameLease) -> MaskFrame {
    let format = MediaFormat::new(
        FourCc::R8,
        frame.meta().format.resolution,
        ColorSpace::Unknown,
    );
    MaskFrame::from_frame_unchecked(FrameLease::allocate_host_owned(format, 0).expect("mask"))
}

#[test]
fn marker_order_and_winding_helpers() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| PointF { x, y });
    assert!(
        quad_signed_area2(square) > 0.0,
        "clockwise on screen is positive"
    );
    for rotation in 0..4u8 {
        let order = marker_order(square, rotation);
        assert_eq!(order[usize::from(rotation)], square[0]);
        assert_eq!(
            RefinedQuad {
                corners: square,
                refined: true,
            }
            .marker_order(rotation),
            order
        );
    }
    assert_eq!(marker_order(square, 4), square, "rotation is taken mod 4");
    let mirrored = [square[0], square[3], square[2], square[1]];
    assert!(quad_signed_area2(mirrored) < 0.0);
    assert_eq!(clockwise_corners(mirrored), square);
    assert_eq!(clockwise_corners(square), square);
    let quad = rounded(square);
    assert_eq!(
        clockwise_quad(ArucoQuad {
            corners: [
                quad.corners[0],
                quad.corners[3],
                quad.corners[2],
                quad.corners[1]
            ],
        }),
        quad
    );
}

#[test]
fn decoders_report_marker_order_for_every_start_corner_and_winding() {
    for (kind, id) in [
        (ArucoDictionaryKind::AprilTag36h11, 31),
        (ArucoDictionaryKind::Aruco4x4_50, 22),
    ] {
        let dict = dictionary(kind);
        for degrees in ANGLES {
            let marker = RotatedMarker::new(kind, id, degrees);
            let frame = marker.frame();
            let truth = marker.truth();
            let mut decoder = QuadDetectionDecoder::new(dict, dict.max_correction_bits);
            let mut refiner = CornerRefiner::default();
            for start in 0..4 {
                for mirror in [false, true] {
                    let what = format!("{kind:?} {degrees} deg, start {start}, mirror {mirror}");
                    let input = permuted(truth, start, mirror);
                    // Integer corners.
                    let quads = ArucoQuads {
                        items: vec![rounded(input)],
                    };
                    let detections = decoder
                        .apply(DecodeQuadsArgs {
                            frame: &frame,
                            quads: &quads,
                        })
                        .expect("decode")
                        .clone();
                    assert_eq!(detections.items.len(), 1, "{what}");
                    let detection = detections.items[0];
                    assert_eq!((detection.id, detection.rotation), (id, 0), "{what}");
                    assert_marker_order(f32_corners(&detection.quad), truth, 1.0, &what);
                    // Refinement keeps the order.
                    let mut refined = RefinedCorners::default();
                    refiner
                        .apply_into(
                            CornerRefineArgs {
                                frame: &frame,
                                detections: &detections,
                            },
                            &mut refined,
                        )
                        .expect("refine");
                    let refined = refined.items[0];
                    assert_marker_order(refined.corners, truth, 1.0, &what);
                    assert_eq!(refined.marker_order(detection.rotation), refined.corners);

                    // Sub-pixel corners.
                    let subpixel = RefinedCorners {
                        items: vec![RefinedQuad {
                            corners: input,
                            refined: false,
                        }],
                    };
                    let mut decoded = ArucoDetections::default();
                    let mut corners = RefinedCorners::default();
                    decoder
                        .apply_subpixel_into(
                            DecodeSubpixelQuadsArgs {
                                frame: &frame,
                                quads: &subpixel,
                            },
                            &mut decoded,
                            &mut corners,
                        )
                        .expect("subpixel decode");
                    assert_eq!(decoded.items.len(), 1, "{what} subpixel");
                    assert_eq!(decoded.items[0].rotation, 0);
                    assert_eq!(decoded.items[0].quad, detection.quad, "{what}");
                    assert_marker_order(corners.items[0].corners, truth, 1e-3, &what);
                    let mut refined = RefinedCorners::default();
                    refiner
                        .apply_corners_into(
                            CornerRefineCornersArgs {
                                frame: &frame,
                                corners: &corners,
                            },
                            &mut refined,
                        )
                        .expect("refine corners");
                    assert_marker_order(refined.items[0].corners, truth, 1.0, &what);
                }
            }
        }
    }
}

#[test]
fn weak_decode_refinement_reports_marker_order() {
    // Corners pulled half a cell or more inside the marker read several bits
    // wrong; the weak-decode refinement finds the outline and decodes again.
    // The corners of that second decode are reordered like any other.
    let kind = ArucoDictionaryKind::AprilTag36h11;
    let dict = dictionary(kind);
    let decode = |frame: &FrameLease, corners: [PointF; 4], refine_weak: bool| {
        let mut decoder = QuadDetectionDecoder::new_with_policy(
            dict,
            dict.max_correction_bits,
            QuadDecodePolicy {
                validation: None,
                refine_weak,
                ..QuadDecodePolicy::default()
            },
        );
        let subpixel = RefinedCorners {
            items: vec![RefinedQuad {
                corners,
                refined: false,
            }],
        };
        let mut detections = ArucoDetections::default();
        let mut refined = RefinedCorners::default();
        decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame,
                    quads: &subpixel,
                },
                &mut detections,
                &mut refined,
            )
            .expect("decode");
        (detections, refined, decoder.last_report())
    };
    for degrees in ANGLES {
        // Small cells, so the insets stay within the refiner's search.
        let marker = RotatedMarker {
            cell: 4.0,
            ..RotatedMarker::new(kind, 31, degrees)
        };
        let frame = marker.frame();
        let truth = marker.truth();
        let side = marker.side();
        let shrunk = |inset: f32| {
            [
                (inset, inset + 1.0),
                (side - inset, inset),
                (side - inset - 1.0, side - inset),
                (inset, side - inset),
            ]
            .map(|(u, v)| marker.to_image(u, v))
        };
        // The smallest inset at which the plain decode is weak (no decode,
        // or more corrections than validation allows).
        let shrunk = [0.5f32, 0.6, 0.7, 0.8, 0.9, 1.0]
            .into_iter()
            .map(|cells| shrunk(cells * marker.cell))
            .find(|&corners| {
                let (plain, _, _) = decode(&frame, corners, false);
                plain.items.first().is_none_or(|d| d.hamming_distance > 3)
            })
            .expect("an inset that decodes weakly");
        for start in 0..4 {
            for mirror in [false, true] {
                let what = format!("{degrees} deg, start {start}, mirror {mirror}");
                let (detections, corners, report) =
                    decode(&frame, permuted(shrunk, start, mirror), true);
                assert_eq!(report.weak_refine_improved_count, 1, "{what}: {report:?}");
                assert_eq!(detections.items.len(), 1, "{what}");
                assert_eq!(detections.items[0].id, 31);
                assert_eq!(detections.items[0].rotation, 0);
                assert!(corners.items[0].refined, "{what}");
                // Small markers refine to within a pixel or two; a wrong
                // order would be a whole side (32 px) off.
                assert_marker_order(corners.items[0].corners, truth, 2.0, &what);
                assert_marker_order(f32_corners(&detections.items[0].quad), truth, 2.5, &what);
            }
        }
    }
}

/// Mask prep, the quad search (runs and byte-mask routes), integer or
/// sub-pixel corners, decode with validation off, validation as its own
/// stage, and refinement: the chain of the staged pipeline.
fn pipeline(
    marker: &RotatedMarker,
    finder_config: CandidateQuadFinderConfig,
    subpixel: bool,
    runs_route: bool,
) -> (ArucoDetections, RefinedCorners) {
    let dict = dictionary(marker.kind);
    let frame = marker.frame();
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut finder = CandidateQuadFinder::new(finder_config);
    let mut quads = ArucoQuads::default();
    if runs_route {
        let mut runs = crate::CompactRunImage::default();
        mask_prep
            .apply_runs_into(&frame, &mut runs)
            .expect("runs prep");
        finder
            .apply_runs_into(&runs, &mut quads)
            .expect("run quads");
    } else {
        let mut mask = mask_for(&frame);
        mask_prep
            .apply(ArucoMaskPrepArgs {
                src: &frame,
                dst: &mut mask,
            })
            .expect("mask prep");
        quads = finder
            .apply(crate::CandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads")
            .0
            .clone();
    }
    let mut decoder =
        QuadDetectionDecoder::new(dict, dict.max_correction_bits).with_validation(None);
    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
    let mut refiner = CornerRefiner::default();
    let mut decoded = ArucoDetections::default();
    let mut validated = ValidatedDetections::default();
    let mut refined = RefinedCorners::default();
    if subpixel {
        let size = (SIZE as usize, SIZE as usize);
        let mut candidates = RefinedCorners::default();
        rescale_quads_subpixel(
            &quads,
            size,
            size,
            SUBPIXEL_QUAD_EDGE_OFFSET,
            &mut candidates,
        );
        let mut corners = RefinedCorners::default();
        decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame: &frame,
                    quads: &candidates,
                },
                &mut decoded,
                &mut corners,
            )
            .expect("decode");
        let mut kept = RefinedCorners::default();
        validator
            .apply_subpixel_into(
                MarkerValidateSubpixelArgs {
                    frame: &frame,
                    detections: &decoded,
                    corners: &corners,
                },
                &mut validated,
                &mut kept,
            )
            .expect("validate");
        for (detection, corners) in validated.kept.items.iter().zip(&kept.items) {
            assert_eq!(
                *detection,
                crate::ArucoDetection2d {
                    quad: rounded(corners.corners),
                    ..*detection
                },
                "the integer quad is the rounded sub-pixel one, in the same order"
            );
        }
        refiner
            .apply_corners_into(
                CornerRefineCornersArgs {
                    frame: &frame,
                    corners: &kept,
                },
                &mut refined,
            )
            .expect("refine");
    } else {
        decoder
            .apply_into(
                DecodeQuadsArgs {
                    frame: &frame,
                    quads: &quads,
                },
                &mut decoded,
            )
            .expect("decode");
        validator
            .apply_into(
                MarkerValidateArgs {
                    frame: &frame,
                    detections: &decoded,
                },
                &mut validated,
            )
            .expect("validate");
        refiner
            .apply_into(
                CornerRefineArgs {
                    frame: &frame,
                    detections: &validated.kept,
                },
                &mut refined,
            )
            .expect("refine");
    }
    (validated.kept, refined)
}

#[test]
fn staged_pipeline_reports_marker_order_at_any_rotation() {
    for (kind, id) in [
        (ArucoDictionaryKind::AprilTag36h11, 31),
        (ArucoDictionaryKind::Aruco4x4_50, 22),
    ] {
        for degrees in ANGLES.into_iter().chain([3.5, 88.0, 151.0, 276.5]) {
            let marker = RotatedMarker::new(kind, id, degrees);
            let truth = marker.truth();
            for subpixel in [false, true] {
                for runs_route in [false, true] {
                    let what =
                        format!("{kind:?} {degrees} deg, subpixel {subpixel}, runs {runs_route}");
                    let (detections, refined) = pipeline(
                        &marker,
                        CandidateQuadFinderConfig::default(),
                        subpixel,
                        runs_route,
                    );
                    assert_eq!(detections.items.len(), 1, "{what}");
                    let detection = detections.items[0];
                    assert_eq!((detection.id, detection.rotation), (id, 0), "{what}");
                    assert_marker_order(f32_corners(&detection.quad), truth, 2.0, &what);
                    assert_marker_order(refined.items[0].corners, truth, 1.0, &what);
                    assert_eq!(
                        refined.items[0].marker_order(detection.rotation),
                        refined.items[0].corners
                    );
                }
            }
        }
    }
}

#[test]
fn hull_fallback_quads_report_marker_order() {
    // A bright notch cut into the top edge leaves Douglas-Peucker with more
    // than four vertices; the hull fallback recovers the quad.
    let kind = ArucoDictionaryKind::AprilTag36h11;
    let no_fallback = CandidateQuadFinderConfig {
        dp_hull_fallback_min_side: 0,
        ..CandidateQuadFinderConfig::default()
    };
    let mut recovered = 0;
    for degrees in ANGLES {
        let marker = RotatedMarker {
            notch: true,
            ..RotatedMarker::new(kind, 31, degrees)
        };
        let truth = marker.truth();
        for subpixel in [false, true] {
            let what = format!("{degrees} deg, subpixel {subpixel}");
            let (without, _) = pipeline(&marker, no_fallback, subpixel, true);
            let (detections, refined) = pipeline(
                &marker,
                CandidateQuadFinderConfig::default(),
                subpixel,
                true,
            );
            recovered += usize::from(without.items.is_empty() && !detections.items.is_empty());
            assert_eq!(detections.items.len(), 1, "{what}");
            assert_eq!(detections.items[0].rotation, 0);
            assert_marker_order(f32_corners(&detections.items[0].quad), truth, 2.0, &what);
            assert_marker_order(refined.items[0].corners, truth, 1.5, &what);
        }
    }
    assert!(
        recovered >= ANGLES.len(),
        "the notch should defeat plain Douglas-Peucker: {recovered} recovered"
    );
}

#[test]
fn catalog_bit_grid_decode_reports_marker_order() {
    use crate::catalog;
    let kind = ArucoDictionaryKind::AprilTag36h11;
    let marker = RotatedMarker {
        cell: 9.0,
        ..RotatedMarker::new(kind, 31, 0.0)
    };
    let frame = marker.frame();
    let truth = marker.truth();
    for rotation in 0..4 {
        for mirror in [false, true] {
            let what = format!("start {rotation}, mirror {mirror}");
            let quads = ArucoQuads {
                items: vec![rounded(permuted(truth, rotation, mirror))],
            };
            let dict = dictionary(kind);
            let mut sampler = crate::BitGridSampler::new(crate::BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode: crate::BitGridSampleMode::Mean3x3,
            });
            let mut grids = catalog::PackedBitGrids::default();
            catalog::sample_bit_grids(&mut sampler, &frame, &quads, &mut grids).expect("sample");
            let mut detections = ArucoDetections::default();
            catalog::decode_bit_grids(
                &crate::QuadDecoder::new(dict),
                &grids,
                &quads,
                &mut detections,
            )
            .expect("decode");
            assert_eq!(detections.items.len(), 1, "{what}");
            assert_eq!(detections.items[0].rotation, 0);
            assert_marker_order(f32_corners(&detections.items[0].quad), truth, 1.0, &what);
        }
    }
}
