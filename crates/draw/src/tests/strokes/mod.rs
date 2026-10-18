use super::*;
use eidos_core::FrameLease;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

const WHITE: Rgba8 = Rgba8 {
    r: 255,
    g: 255,
    b: 255,
    a: 255,
};

fn frame(width: u32, height: u32, format: FixtureFormat) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .build()
        .expect("frame")
}

fn stroke(thickness: u32, line_type: LineType) -> Stroke {
    Stroke {
        thickness,
        line_type,
    }
}

fn config(stroke: Stroke) -> DrawConfig {
    DrawConfig {
        stroke,
        ..DrawConfig::default()
    }
}

/// Draws `primitives` white on black onto a fresh packed frame.
fn draw(width: u32, height: u32, stroke: Stroke, primitives: &[DrawPrimitive]) -> FrameLease {
    let mut frame = frame(width, height, FixtureFormat::Rgb3);
    PrimitiveDrawer::new(config(stroke))
        .apply(DrawArgs {
            frame: &mut frame,
            primitives,
        })
        .expect("draw");
    frame
}

/// The red channel of every pixel of a packed RGB frame, row by row.
fn reds(frame: &mut FrameLease) -> Vec<Vec<u8>> {
    let width = frame.descriptor().width as usize;
    let plane = frame.planes().pop().expect("plane");
    plane
        .data()
        .chunks(width * 3)
        .map(|row| row.chunks(3).map(|pixel| pixel[0]).collect())
        .collect()
}

/// `#` where the red channel is lit, `.` elsewhere.
fn art(frame: &mut FrameLease) -> Vec<String> {
    reds(frame)
        .iter()
        .map(|row| row.iter().map(|&v| if v > 0 { '#' } else { '.' }).collect())
        .collect()
}

fn rows(art: &[&str]) -> Vec<String> {
    art.iter().map(|row| row.to_string()).collect()
}

fn point(x: i32, y: i32) -> PointI {
    PointI { x, y }
}

fn line(start: PointI, end: PointI) -> DrawPrimitive {
    DrawPrimitive::Line {
        start,
        end,
        color: WHITE,
    }
}

#[test]
fn thickness_one_is_the_single_pixel_line() {
    let mut frame = draw(11, 11, Stroke::default(), &[line(point(2, 5), point(8, 5))]);
    let mut zero = draw(
        11,
        11,
        stroke(0, LineType::Connected8),
        &[line(point(2, 5), point(8, 5))],
    );
    let expected = rows(&[
        "...........",
        "...........",
        "...........",
        "...........",
        "...........",
        "..#######..",
        "...........",
        "...........",
        "...........",
        "...........",
        "...........",
    ]);
    assert_eq!(art(&mut frame), expected);
    assert_eq!(art(&mut zero), expected);
}

#[test]
fn thick_horizontal_line_matches_opencv() {
    // OpenCV `cv2.line` with thickness 3.
    let mut frame = draw(
        11,
        11,
        stroke(3, LineType::Connected8),
        &[line(point(2, 5), point(8, 5))],
    );
    assert_eq!(
        art(&mut frame),
        rows(&[
            "...........",
            "...........",
            "...........",
            "..#######..",
            ".#########.",
            "###########",
            ".#########.",
            "..#######..",
            "...........",
            "...........",
            "...........",
        ])
    );
}

#[test]
fn thick_diagonal_lines_match_opencv() {
    // OpenCV `cv2.line` with thickness 3 and 2.
    let mut three = draw(
        14,
        14,
        stroke(3, LineType::Connected8),
        &[line(point(2, 2), point(11, 11))],
    );
    assert_eq!(
        art(&mut three),
        rows(&[
            "..#...........",
            ".###..........",
            "#####.........",
            ".#####........",
            "..#####.......",
            "...#####......",
            "....#####.....",
            ".....#####....",
            "......#####...",
            ".......#####..",
            "........#####.",
            ".........#####",
            "..........###.",
            "...........#..",
        ])
    );
    let mut two = draw(
        14,
        14,
        stroke(2, LineType::Connected8),
        &[line(point(2, 3), point(10, 7))],
    );
    assert_eq!(
        art(&mut two),
        rows(&[
            "..............",
            "..............",
            "..#...........",
            ".####.........",
            "..#####.......",
            "....#####.....",
            "......#####...",
            "........####..",
            "..........#...",
            "..............",
            "..............",
            "..............",
            "..............",
            "..............",
        ])
    );
}

#[test]
fn thick_rectangle_outline_matches_opencv() {
    // OpenCV `cv2.rectangle` from (1, 1) to (8, 6) with thickness 2.
    let mut frame = draw(
        11,
        11,
        stroke(2, LineType::Connected8),
        &[DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: 1,
                width: 8,
                height: 6,
            },
            color: WHITE,
            filled: false,
        }],
    );
    assert_eq!(
        art(&mut frame),
        rows(&[
            ".########..",
            "##########.",
            "##########.",
            "###....###.",
            "###....###.",
            "##########.",
            "##########.",
            ".########..",
            "...........",
            "...........",
            "...........",
        ])
    );
}

#[test]
fn thick_circle_outline_matches_opencv() {
    // OpenCV `cv2.circle` with radius 4 and thickness 3 in a frame that holds
    // it whole.
    let mut frame = draw(
        11,
        11,
        stroke(3, LineType::Connected8),
        &[DrawPrimitive::Circle {
            center: point(5, 5),
            radius: 4,
            color: WHITE,
            filled: false,
        }],
    );
    assert_eq!(
        art(&mut frame),
        rows(&[
            "..#######..",
            ".#########.",
            "###########",
            "###########",
            "####...####",
            "####...####",
            "####...####",
            "###########",
            "###########",
            ".#########.",
            "..#######..",
        ])
    );
}

#[test]
fn filled_circles_and_rectangles_ignore_the_stroke() {
    let primitives = [
        DrawPrimitive::Circle {
            center: point(6, 6),
            radius: 3,
            color: WHITE,
            filled: true,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: 0,
                y: 0,
                width: 3,
                height: 2,
            },
            color: WHITE,
            filled: true,
        },
    ];
    let mut thin = draw(12, 12, Stroke::default(), &primitives);
    let mut thick = draw(12, 12, stroke(5, LineType::AntiAliased), &primitives);
    assert_eq!(reds(&mut thin), reds(&mut thick));
}

#[test]
fn anti_aliased_diagonal_has_exact_coverage() {
    // The line's own pixels are fully lit. Each neighbour sits 1/sqrt(2)
    // pixel off the line, so covers 1 - 1/sqrt(2) of a pixel: 75 of 255.
    let mut frame = draw(
        9,
        9,
        stroke(1, LineType::AntiAliased),
        &[line(point(1, 1), point(7, 7))],
    );
    let red = reds(&mut frame);
    assert_eq!(
        red,
        vec![
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
            vec![0, 255, 75, 0, 0, 0, 0, 0, 0],
            vec![0, 75, 255, 75, 0, 0, 0, 0, 0],
            vec![0, 0, 75, 255, 75, 0, 0, 0, 0],
            vec![0, 0, 0, 75, 255, 75, 0, 0, 0],
            vec![0, 0, 0, 0, 75, 255, 75, 0, 0],
            vec![0, 0, 0, 0, 0, 75, 255, 75, 0],
            vec![0, 0, 0, 0, 0, 0, 75, 255, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        ]
    );
    for y in 0..9 {
        for x in 0..9 {
            assert_eq!(red[y][x], red[x][y], "symmetric about the diagonal");
        }
    }
}

#[test]
fn anti_aliased_shallow_line_splits_coverage_between_rows() {
    let mut frame = draw(
        8,
        5,
        stroke(1, LineType::AntiAliased),
        &[line(point(0, 1), point(6, 3))],
    );
    assert_eq!(
        reds(&mut frame),
        vec![
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![255, 174, 94, 13, 0, 0, 0, 0],
            vec![13, 94, 174, 255, 174, 94, 13, 0],
            vec![0, 0, 0, 13, 94, 174, 255, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
        ]
    );
}

#[test]
fn anti_aliased_thick_horizontal_line_has_half_covered_edges() {
    // Thickness 2 centred on row 4: the centre row is full, the rows either
    // side are half covered, and the two ends fade past the endpoints.
    let mut frame = draw(
        8,
        9,
        stroke(2, LineType::AntiAliased),
        &[line(point(1, 4), point(6, 4))],
    );
    assert_eq!(
        reds(&mut frame),
        vec![
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![22, 128, 128, 128, 128, 128, 128, 22],
            vec![128, 255, 255, 255, 255, 255, 255, 128],
            vec![22, 128, 128, 128, 128, 128, 128, 22],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0, 0, 0, 0],
        ]
    );
}

#[test]
fn anti_aliased_circle_outline_is_symmetric() {
    let mut frame = draw(
        13,
        13,
        stroke(1, LineType::AntiAliased),
        &[DrawPrimitive::Circle {
            center: point(6, 6),
            radius: 5,
            color: WHITE,
            filled: false,
        }],
    );
    let red = reds(&mut frame);
    // A full pixel on the ring at each compass point, half-lit beside it.
    assert_eq!(red[6][11], 255);
    assert_eq!(red[6][1], 255);
    assert_eq!(red[1][6], 255);
    assert_eq!(red[11][6], 255);
    assert_eq!(red[6][0], 0);
    for y in 0..13 {
        for x in 0..13 {
            assert_eq!(red[y][x], red[x][y], "symmetric about the diagonal");
            assert_eq!(red[y][x], red[12 - y][x], "symmetric about the row");
        }
    }
}

#[test]
fn anti_aliased_alpha_scales_the_coverage() {
    // Half-transparent white over black: the lit pixel gets half the
    // intensity, its neighbour a coverage-scaled share of that.
    let mut frame = frame(9, 9, FixtureFormat::Rgb3);
    PrimitiveDrawer::new(config(stroke(1, LineType::AntiAliased)))
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Line {
                start: point(1, 1),
                end: point(7, 7),
                color: Rgba8 { a: 128, ..WHITE },
            }],
        })
        .expect("draw");
    let red = reds(&mut frame);
    assert_eq!(red[4][4], 128);
    assert_eq!(red[3][4], 38);
}

#[test]
fn thick_line_clips_at_frame_edges() {
    // Thickness 3 on the top row: rows 0 to 2 are lit, the rest of the frame
    // stays dark and the ends run off the frame without faulting.
    let mut frame = draw(
        5,
        5,
        stroke(3, LineType::Connected8),
        &[line(point(0, 0), point(4, 0))],
    );
    assert_eq!(
        art(&mut frame),
        rows(&["#####", "#####", "#####", ".....", "....."])
    );
}

#[test]
fn anti_aliased_line_clips_at_frame_edges() {
    let mut frame = draw(
        5,
        5,
        stroke(1, LineType::AntiAliased),
        &[line(point(-3, 2), point(7, 2))],
    );
    assert_eq!(
        reds(&mut frame),
        vec![
            vec![0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0],
            vec![255, 255, 255, 255, 255],
            vec![0, 0, 0, 0, 0],
            vec![0, 0, 0, 0, 0],
        ]
    );
}

#[test]
fn far_off_frame_anti_aliased_line_faults_nothing() {
    let mut frame = draw(
        5,
        5,
        stroke(2, LineType::AntiAliased),
        &[line(point(-100_000, -100_000), point(100_000, 100_000))],
    );
    let red = reds(&mut frame);
    for i in 0..5 {
        assert_eq!(red[i][i], 255, "the line's own pixels are lit");
    }
}

#[test]
fn thick_line_outside_the_frame_still_reaches_it_in_a_batch() {
    // The line lies one row above the frame; its thickness 5 reaches rows 0
    // to 2. Batch culling must keep it, and match the unbatched draw.
    let primitives = [line(point(-10, -1), point(10, -1))];
    let mut direct = draw(5, 5, stroke(5, LineType::Connected8), &primitives);
    let batch = PreparedDrawBatch::new(primitives.to_vec());
    let mut batched = frame(5, 5, FixtureFormat::Rgb3);
    PrimitiveDrawer::new(config(stroke(5, LineType::Connected8)))
        .apply_batch(PreparedDrawBatchArgs {
            frame: &mut batched,
            batch: &batch,
        })
        .expect("draw");
    assert_eq!(
        art(&mut batched),
        rows(&["#####", "#####", "#####", ".....", "....."])
    );
    assert_eq!(reds(&mut direct), reds(&mut batched));
}

#[test]
fn borrowed_shapes_draw_the_same_pixels_as_primitives() {
    let points = [point(1, 1), point(8, 2), point(6, 8), point(2, 6)];
    for stroke in [
        Stroke::default(),
        stroke(3, LineType::Connected8),
        stroke(2, LineType::AntiAliased),
    ] {
        let mut owned = draw(
            10,
            10,
            stroke,
            &[DrawPrimitive::Polyline {
                points: points.to_vec(),
                closed: true,
                color: WHITE,
            }],
        );
        let mut borrowed = frame(10, 10, FixtureFormat::Rgb3);
        PrimitiveDrawer::new(config(stroke))
            .polyline(&mut borrowed, &points, true, WHITE)
            .expect("polyline");
        assert_eq!(reds(&mut owned), reds(&mut borrowed), "polyline {stroke:?}");

        let mut owned = draw(
            10,
            10,
            stroke,
            &[DrawPrimitive::Polygon {
                points: points.to_vec(),
                color: WHITE,
                filled: false,
            }],
        );
        let mut borrowed = frame(10, 10, FixtureFormat::Rgb3);
        PrimitiveDrawer::new(config(stroke))
            .polygon(&mut borrowed, &points, false, WHITE)
            .expect("polygon");
        assert_eq!(reds(&mut owned), reds(&mut borrowed), "outline {stroke:?}");

        let mut owned = draw(
            10,
            10,
            stroke,
            &[DrawPrimitive::Polygon {
                points: points.to_vec(),
                color: WHITE,
                filled: true,
            }],
        );
        let mut borrowed = frame(10, 10, FixtureFormat::Rgb3);
        PrimitiveDrawer::new(config(stroke))
            .polygon(&mut borrowed, &points, true, WHITE)
            .expect("polygon");
        assert_eq!(reds(&mut owned), reds(&mut borrowed), "fill {stroke:?}");

        let mut owned = draw(10, 10, stroke, &[line(point(0, 9), point(9, 0))]);
        let mut borrowed = frame(10, 10, FixtureFormat::Rgb3);
        PrimitiveDrawer::new(config(stroke))
            .line(&mut borrowed, point(0, 9), point(9, 0), WHITE)
            .expect("line");
        assert_eq!(reds(&mut owned), reds(&mut borrowed), "line {stroke:?}");
    }
}

#[test]
fn luma_frames_take_the_same_stroke_as_packed_frames() {
    let primitives = [
        line(point(1, 1), point(9, 6)),
        DrawPrimitive::Circle {
            center: point(5, 9),
            radius: 3,
            color: WHITE,
            filled: false,
        },
    ];
    for stroke in [
        stroke(3, LineType::Connected8),
        stroke(1, LineType::AntiAliased),
        stroke(2, LineType::AntiAliased),
    ] {
        let mut packed = draw(12, 12, stroke, &primitives);
        let mut luma = frame(12, 12, FixtureFormat::R8);
        PrimitiveDrawer::new(config(stroke))
            .apply(DrawArgs {
                frame: &mut luma,
                primitives: &primitives,
            })
            .expect("draw");
        let luma_plane = luma.planes().pop().expect("plane");
        let luma_data = luma_plane.data().to_vec();
        let packed_red: Vec<u8> = reds(&mut packed).concat();
        assert_eq!(luma_data, packed_red, "{stroke:?}");
    }
}

#[test]
fn draw_primitives_op_exposes_thickness_and_line_type() {
    let op = crate::catalog::operations()
        .iter()
        .find(|op| op.name == "draw.primitives")
        .expect("draw.primitives");
    let names: Vec<&str> = op.params.iter().map(|spec| spec.name).collect();
    assert!(names.contains(&"blend"));
    assert!(names.contains(&"thickness"));
    assert!(names.contains(&"line_type"));
}

#[test]
fn strokes_are_symmetric_under_reversal_and_transposition() {
    // A steep line exercises the minor-axis band the shallow tests do not.
    let (a, b) = (point(2, 1), point(5, 10));
    let transposed = |p: PointI| point(p.y, p.x);
    for stroke in [
        stroke(3, LineType::Connected8),
        stroke(1, LineType::AntiAliased),
        stroke(4, LineType::AntiAliased),
    ] {
        let mut forward = draw(12, 12, stroke, &[line(a, b)]);
        let mut backward = draw(12, 12, stroke, &[line(b, a)]);
        let mut swapped = draw(12, 12, stroke, &[line(transposed(a), transposed(b))]);
        let forward_reds = reds(&mut forward);
        assert_eq!(forward_reds, reds(&mut backward), "reversed {stroke:?}");
        let swapped_reds = reds(&mut swapped);
        for y in 0..12 {
            for x in 0..12 {
                assert_eq!(
                    forward_reds[y][x], swapped_reds[x][y],
                    "transposed {stroke:?} at ({x}, {y})"
                );
            }
        }
    }
}
