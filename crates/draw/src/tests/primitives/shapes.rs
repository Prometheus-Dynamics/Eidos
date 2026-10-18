use super::*;

#[test]
fn closed_polyline_draws_final_segment() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Polyline {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 2, y: 0 },
                    PointI { x: 2, y: 2 },
                ],
                closed: true,
                color: Rgba8::GREEN,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 0]);
    assert_eq!(&plane.data()[12..15], &[0, 255, 0]);
    assert_eq!(&plane.data()[24..27], &[0, 255, 0]);
}

#[test]
fn filled_polygon_draws_interior_and_preserves_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Polygon {
                points: vec![
                    PointI { x: 1, y: 1 },
                    PointI { x: 3, y: 1 },
                    PointI { x: 3, y: 2 },
                    PointI { x: 1, y: 2 },
                ],
                color: Rgba8::BLUE,
                filled: true,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    let row_stride = 22;
    assert_eq!(
        &plane.data()[row_stride + 4..row_stride + 8],
        &[0, 0, 255, 255]
    );
    assert_eq!(
        &plane.data()[row_stride + 12..row_stride + 16],
        &[0, 0, 255, 255]
    );
    assert_eq!(
        &plane.data()[2 * row_stride + 8..2 * row_stride + 12],
        &[0, 0, 255, 255]
    );
    assert_eq!(&plane.data()[20..22], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[42..44], &[0xA5, 0xA5]);
}

#[test]
fn polygon_clips_edges_outside_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Polygon {
                points: vec![
                    PointI { x: 1, y: -2 },
                    PointI { x: 3, y: 1 },
                    PointI { x: 1, y: 4 },
                    PointI { x: -1, y: 1 },
                ],
                color: Rgba8::RED,
                filled: false,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[255, 0, 0]);
    assert_eq!(&plane.data()[6..9], &[255, 0, 0]);
    assert_eq!(&plane.data()[18..21], &[255, 0, 0]);
    assert_eq!(&plane.data()[24..27], &[255, 0, 0]);
}

#[test]
fn draws_quad_outline_from_geometry_type() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Quad {
                quad: Quad::from_points_i([
                    PointI { x: 1, y: 1 },
                    PointI { x: 3, y: 1 },
                    PointI { x: 3, y: 3 },
                    PointI { x: 1, y: 3 },
                ]),
                color: Rgba8::GREEN,
                filled: false,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[15..18], &[0, 255, 0]);
    assert_eq!(&plane.data()[21..24], &[0, 255, 0]);
    assert_eq!(&plane.data()[45..48], &[0, 255, 0]);
    assert_eq!(&plane.data()[30..33], &[0, 0, 0]);
}

#[test]
fn draws_filled_quad_from_float_corners() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Quad {
                quad: Quad::new([
                    PointF { x: 1.2, y: 1.1 },
                    PointF { x: 3.1, y: 1.0 },
                    PointF { x: 3.2, y: 2.2 },
                    PointF { x: 1.0, y: 2.0 },
                ]),
                color: Rgba8::BLUE,
                filled: true,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[18..21], &[0, 0, 255]);
    assert_eq!(&plane.data()[21..24], &[0, 0, 255]);
    assert_eq!(&plane.data()[33..36], &[0, 0, 255]);
}

#[test]
fn draws_rotated_rect_outline() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::RotatedRect {
                rect: RotatedRect::new(
                    PointF { x: 2.0, y: 2.0 },
                    SizeF {
                        width: 2.0,
                        height: 2.0,
                    },
                    0.0,
                ),
                color: Rgba8::RED,
                filled: false,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[18..21], &[255, 0, 0]);
    assert_eq!(&plane.data()[24..27], &[255, 0, 0]);
    assert_eq!(&plane.data()[48..51], &[255, 0, 0]);
    assert_eq!(&plane.data()[36..39], &[0, 0, 0]);
}

#[test]
fn draws_luma_frame_with_documented_grayscale_policy() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[
                DrawPrimitive::Point {
                    point: PointI { x: 0, y: 0 },
                    color: Rgba8::RED,
                },
                DrawPrimitive::Line {
                    start: PointI { x: 1, y: 0 },
                    end: PointI { x: 2, y: 0 },
                    color: Rgba8::GREEN,
                },
            ],
        })
        .expect("draw");

    assert_eq!(grayscale_draw_policy(), GrayscaleDrawPolicy::RgbaLuma);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[77, 149, 149]);
}

#[test]
fn additive_blend_and_overlay_policy_are_explicit() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig {
        blend: BlendMode::Additive,
        ..DrawConfig::default()
    })
    .apply(DrawArgs {
        frame: &mut frame,
        primitives: &[
            DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8 {
                    r: 20,
                    g: 30,
                    b: 40,
                    a: 255,
                },
            },
            DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8 {
                    r: 250,
                    g: 10,
                    b: 240,
                    a: 128,
                },
            },
        ],
    })
    .expect("draw");

    assert_eq!(Stroke::default().line_type, LineType::Connected8);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[145, 35, 160]);
}

#[test]
fn keypoint_track_frustum_and_border_circle_primitives_draw() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 6,
        height: 6,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[
                DrawPrimitive::Keypoint {
                    point: PointI { x: 2, y: 2 },
                    radius: 1,
                    color: Rgba8::RED,
                },
                DrawPrimitive::Track {
                    previous: PointI { x: 0, y: 5 },
                    current: PointI { x: 5, y: 5 },
                    color: Rgba8::GREEN,
                    head_len: 1,
                },
                DrawPrimitive::Frustum {
                    corners: [
                        PointI { x: 0, y: 0 },
                        PointI { x: 1, y: 0 },
                        PointI { x: 1, y: 1 },
                        PointI { x: 0, y: 1 },
                        PointI { x: 4, y: 0 },
                        PointI { x: 5, y: 0 },
                        PointI { x: 5, y: 1 },
                        PointI { x: 4, y: 1 },
                    ],
                    color: Rgba8::BLUE,
                },
                DrawPrimitive::Circle {
                    center: PointI { x: 0, y: 0 },
                    radius: 2,
                    color: Rgba8 {
                        r: 255,
                        g: 255,
                        b: 255,
                        a: 255,
                    },
                    filled: false,
                },
            ],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[42..45], &[255, 0, 0]);
    assert_eq!(&plane.data()[90..93], &[0, 255, 0]);
    assert_eq!(&plane.data()[15..18], &[0, 0, 255]);
    assert_eq!(&plane.data()[36..39], &[255, 255, 255]);
}

#[test]
fn rejects_read_only_compressed_and_gpu_only_frames_for_drawing() {
    let mut read_only = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .read_only()
    .build()
    .expect("read-only frame");
    let err = PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut read_only,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8::GREEN,
            }],
        })
        .expect_err("read-only frame should fail");
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));

    let mut compressed = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed frame");
    let err = PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut compressed,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8::GREEN,
            }],
        })
        .expect_err("compressed frame should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));

    for format in [FixtureFormat::Nv12, FixtureFormat::Yuyv] {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .build()
        .expect("non-packed frame");
        let err = PrimitiveDrawer::new(DrawConfig::default())
            .apply(DrawArgs {
                frame: &mut frame,
                primitives: &[DrawPrimitive::Point {
                    point: PointI { x: 0, y: 0 },
                    color: Rgba8::GREEN,
                }],
            })
            .expect_err("non-packed frame should not be converted for drawing");
        assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
    }

    let mut gpu_only = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build_gpu_only()
    .expect("gpu-only frame");
    let err = PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut gpu_only,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8::GREEN,
            }],
        })
        .expect_err("gpu-only frame should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}
