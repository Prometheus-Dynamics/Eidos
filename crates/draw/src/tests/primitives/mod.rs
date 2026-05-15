use super::*;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn draws_point_with_rgb_channel_order() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 1, y: 0 },
                color: Rgba8::RED,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..6], &[0, 0, 0, 255, 0, 0]);
}

#[test]
fn draws_point_with_bgr_channel_order() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8::RED,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 255]);
}

#[test]
fn draws_point_with_bgra_channel_order_and_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Point {
                point: PointI { x: 0, y: 0 },
                color: Rgba8 {
                    r: 1,
                    g: 2,
                    b: 3,
                    a: 4,
                },
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[3, 2, 1, 4]);
}

#[test]
fn prepared_draw_batch_precomputes_primitive_bounds() {
    let primitives = vec![
        DrawPrimitive::Point {
            point: PointI { x: 3, y: 4 },
            color: Rgba8::RED,
        },
        DrawPrimitive::Circle {
            center: PointI { x: 10, y: 12 },
            radius: 3,
            color: Rgba8::GREEN,
            filled: false,
        },
    ];
    let batch = PreparedDrawBatch::new(primitives.clone());
    let mut reused_bounds = Vec::with_capacity(4);
    PreparedDrawBatch::fill_bounds_for(&primitives, &mut reused_bounds);

    assert_eq!(batch.len(), 2);
    assert_eq!(reused_bounds, batch.bounds());
    assert!(reused_bounds.capacity() >= 4);
    assert_eq!(
        batch.bounds()[0],
        RectI {
            x: 3,
            y: 4,
            width: 1,
            height: 1,
        }
    );
    assert_eq!(
        batch.bounds()[1],
        RectI {
            x: 7,
            y: 9,
            width: 7,
            height: 7,
        }
    );
}

#[test]
fn prepared_draw_batch_replace_reuses_bounds_capacity() {
    let mut batch = PreparedDrawBatch::new(vec![
        DrawPrimitive::Point {
            point: PointI { x: 3, y: 4 },
            color: Rgba8::RED,
        },
        DrawPrimitive::Circle {
            center: PointI { x: 10, y: 12 },
            radius: 3,
            color: Rgba8::GREEN,
            filled: false,
        },
    ]);
    let old_capacity = batch.bounds_capacity();

    batch.replace(vec![DrawPrimitive::Rect {
        rect: RectI {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        },
        color: Rgba8::BLUE,
        filled: true,
    }]);

    assert_eq!(batch.len(), 1);
    assert!(batch.bounds_capacity() >= old_capacity);
    assert_eq!(
        batch.bounds()[0],
        RectI {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        }
    );
}

#[test]
fn prepared_draw_batch_empty_replace_clears_bounds_without_dropping_capacity() {
    let mut batch = PreparedDrawBatch::new(vec![
        DrawPrimitive::Point {
            point: PointI { x: 3, y: 4 },
            color: Rgba8::RED,
        },
        DrawPrimitive::Circle {
            center: PointI { x: 10, y: 12 },
            radius: 3,
            color: Rgba8::GREEN,
            filled: false,
        },
    ]);
    let old_capacity = batch.bounds_capacity();

    batch.replace(Vec::<DrawPrimitive>::new());

    assert_eq!(batch.len(), 0);
    assert!(batch.primitives().is_empty());
    assert!(batch.bounds().is_empty());
    assert!(batch.bounds_capacity() >= old_capacity);
}

#[test]
fn prepared_draw_batch_matches_direct_draw_and_culls_offscreen_bounds() {
    let primitives = vec![
        DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 2,
            },
            color: Rgba8::RED,
            filled: true,
        },
        DrawPrimitive::Point {
            point: PointI { x: 200, y: 200 },
            color: Rgba8::GREEN,
        },
    ];
    let batch = PreparedDrawBatch::new(primitives.clone());
    let mut direct = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("direct");
    let mut prepared = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("prepared");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut direct,
            primitives: &primitives,
        })
        .expect("direct draw");
    PrimitiveDrawer::new(DrawConfig::default())
        .apply_batch(PreparedDrawBatchArgs {
            frame: &mut prepared,
            batch: &batch,
        })
        .expect("prepared draw");

    assert_eq!(prepared.planes()[0].data(), direct.planes()[0].data());
}

#[test]
fn draws_clipped_rect_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Rect {
                rect: RectI {
                    x: -1,
                    y: 1,
                    width: 4,
                    height: 3,
                },
                color: Rgba8 {
                    r: 5,
                    g: 6,
                    b: 7,
                    a: 8,
                },
                filled: false,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[16..18], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[18..22], &[5, 6, 7, 8]);
    assert_eq!(&plane.data()[22..26], &[5, 6, 7, 8]);
    assert_eq!(&plane.data()[26..30], &[5, 6, 7, 8]);
    assert_eq!(&plane.data()[34..36], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[44..48], &[5, 6, 7, 8]);
    assert_eq!(&plane.data()[52..54], &[0xA5, 0xA5]);
}

#[test]
fn draws_clipped_diagonal_line() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(1)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Line {
                start: PointI { x: -1, y: -1 },
                end: PointI { x: 3, y: 3 },
                color: Rgba8::BLUE,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 255]);
    assert_eq!(&plane.data()[13 + 3..13 + 6], &[0, 0, 255]);
    assert_eq!(&plane.data()[26 + 6..26 + 9], &[0, 0, 255]);
    assert_eq!(&plane.data()[39 + 9..39 + 12], &[0, 0, 255]);
    assert_eq!(&plane.data()[12..13], &[0xA5]);
}

#[test]
fn draws_one_column_line_and_rect_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[
                DrawPrimitive::Line {
                    start: PointI { x: 0, y: -2 },
                    end: PointI { x: 0, y: 6 },
                    color: Rgba8::RED,
                },
                DrawPrimitive::Rect {
                    rect: RectI {
                        x: 0,
                        y: 1,
                        width: 1,
                        height: 3,
                    },
                    color: Rgba8::GREEN,
                    filled: true,
                },
            ],
        })
        .expect("one-column draw");

    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let expected_rows = [
        [255, 0, 0],
        [0, 255, 0],
        [0, 255, 0],
        [0, 255, 0],
        [255, 0, 0],
    ];
    for (y, expected) in expected_rows.iter().enumerate() {
        assert_eq!(&plane.data()[y * stride..y * stride + 3], expected);
        assert_eq!(
            &plane.data()[y * stride + 3..y * stride + stride],
            &[0xA5, 0xA5],
            "row {y} padding"
        );
    }
}

#[test]
fn clips_lines_at_every_frame_edge() {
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
            primitives: &[
                DrawPrimitive::Line {
                    start: PointI { x: -2, y: 0 },
                    end: PointI { x: 1, y: 0 },
                    color: Rgba8::RED,
                },
                DrawPrimitive::Line {
                    start: PointI { x: 1, y: 2 },
                    end: PointI { x: 4, y: 2 },
                    color: Rgba8::GREEN,
                },
                DrawPrimitive::Line {
                    start: PointI { x: 2, y: -2 },
                    end: PointI { x: 2, y: 1 },
                    color: Rgba8::BLUE,
                },
                DrawPrimitive::Line {
                    start: PointI { x: 0, y: 1 },
                    end: PointI { x: 0, y: 4 },
                    color: Rgba8 {
                        r: 255,
                        g: 255,
                        b: 255,
                        a: 255,
                    },
                },
            ],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[255, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[255, 0, 0]);
    assert_eq!(&plane.data()[6..9], &[0, 0, 255]);
    assert_eq!(&plane.data()[9..12], &[255, 255, 255]);
    assert_eq!(&plane.data()[15..18], &[0, 0, 255]);
    assert_eq!(&plane.data()[18..21], &[255, 255, 255]);
    assert_eq!(&plane.data()[21..24], &[0, 255, 0]);
    assert_eq!(&plane.data()[24..27], &[0, 255, 0]);
}

#[test]
fn draws_arrow_with_head() {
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
            primitives: &[DrawPrimitive::Arrow {
                start: PointI { x: 0, y: 2 },
                end: PointI { x: 4, y: 2 },
                color: Rgba8::RED,
                head_len: 2,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[30..33], &[255, 0, 0]);
    assert_eq!(&plane.data()[42..45], &[255, 0, 0]);
    assert_eq!(&plane.data()[21..24], &[255, 0, 0]);
    assert_eq!(&plane.data()[51..54], &[255, 0, 0]);
}

#[test]
fn draws_vector_from_delta() {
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
            primitives: &[DrawPrimitive::Vector {
                start: PointI { x: 2, y: 0 },
                dx: 0,
                dy: 4,
                color: Rgba8::GREEN,
                head_len: 2,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[6..9], &[0, 255, 0]);
    assert_eq!(&plane.data()[66..69], &[0, 255, 0]);
    assert_eq!(&plane.data()[48..51], &[0, 255, 0]);
    assert_eq!(&plane.data()[54..57], &[0, 255, 0]);
}

#[test]
fn zero_length_arrow_draws_single_point() {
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
            primitives: &[DrawPrimitive::Arrow {
                start: PointI { x: 1, y: 1 },
                end: PointI { x: 1, y: 1 },
                color: Rgba8::BLUE,
                head_len: 2,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[12..15], &[0, 0, 255]);
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[24..27], &[0, 0, 0]);
}

#[test]
fn draws_open_polyline_segments_without_closing() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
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
                closed: false,
                color: Rgba8::RED,
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[255, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[255, 0, 0]);
    assert_eq!(&plane.data()[6..9], &[255, 0, 0]);
    assert_eq!(&plane.data()[18..21], &[255, 0, 0]);
    assert_eq!(&plane.data()[30..33], &[255, 0, 0]);
    assert_eq!(&plane.data()[24..27], &[0, 0, 0]);
}

#[test]
fn draws_clipped_horizontal_line_as_span() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("frame");

    PrimitiveDrawer::new(DrawConfig::default())
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[DrawPrimitive::Line {
                start: PointI { x: 6, y: 1 },
                end: PointI { x: -2, y: 1 },
                color: Rgba8 {
                    r: 1,
                    g: 2,
                    b: 3,
                    a: 4,
                },
            }],
        })
        .expect("draw");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..20], &[0; 20]);
    assert_eq!(&plane.data()[20..22], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[22..42], &[1, 2, 3, 4].repeat(5));
    assert_eq!(&plane.data()[42..44], &[0xA5, 0xA5]);
}

#[test]
fn span_blend_modes_match_expected_packed_layouts() {
    for (format, base, expected_source_over, expected_additive) in [
        (
            FixtureFormat::Rgb3,
            vec![10, 20, 30, 10, 20, 30, 10, 20, 30],
            vec![55, 30, 25, 55, 30, 25, 55, 30, 25],
            vec![15, 30, 45, 15, 30, 45, 15, 30, 45],
        ),
        (
            FixtureFormat::Bgr3,
            vec![10, 20, 30, 10, 20, 30, 10, 20, 30],
            vec![15, 30, 65, 15, 30, 65, 15, 30, 65],
            vec![25, 30, 35, 25, 30, 35, 25, 30, 35],
        ),
        (
            FixtureFormat::Rgba,
            vec![10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40],
            vec![55, 30, 25, 255, 55, 30, 25, 255, 55, 30, 25, 255],
            vec![15, 30, 45, 255, 15, 30, 45, 255, 15, 30, 45, 255],
        ),
        (
            FixtureFormat::Bgra,
            vec![10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40],
            vec![15, 30, 65, 255, 15, 30, 65, 255, 15, 30, 65, 255],
            vec![25, 30, 35, 255, 25, 30, 35, 255, 25, 30, 35, 255],
        ),
    ] {
        let mut source_over_frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 1,
        })
        .format(format)
        .build()
        .expect("source-over frame");
        source_over_frame
            .visible_rows_mut(0)
            .expect("source-over rows")
            .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&base));
        PrimitiveDrawer::new(DrawConfig {
            blend: BlendMode::SourceOver,
            ..DrawConfig::default()
        })
        .apply(DrawArgs {
            frame: &mut source_over_frame,
            primitives: &[DrawPrimitive::Rect {
                rect: RectI {
                    x: 0,
                    y: 0,
                    width: 3,
                    height: 1,
                },
                color: Rgba8 {
                    r: 100,
                    g: 40,
                    b: 20,
                    a: 128,
                },
                filled: true,
            }],
        })
        .expect("source-over span");
        assert_eq!(
            &source_over_frame
                .planes()
                .pop()
                .expect("source-over plane")
                .data()[0..expected_source_over.len()],
            expected_source_over.as_slice(),
            "{format:?} source-over"
        );

        let mut additive_frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 1,
        })
        .format(format)
        .build()
        .expect("additive frame");
        additive_frame
            .visible_rows_mut(0)
            .expect("additive rows")
            .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&base));
        PrimitiveDrawer::new(DrawConfig {
            blend: BlendMode::Additive,
            ..DrawConfig::default()
        })
        .apply(DrawArgs {
            frame: &mut additive_frame,
            primitives: &[DrawPrimitive::Rect {
                rect: RectI {
                    x: 0,
                    y: 0,
                    width: 3,
                    height: 1,
                },
                color: Rgba8 {
                    r: 10,
                    g: 20,
                    b: 30,
                    a: 128,
                },
                filled: true,
            }],
        })
        .expect("additive span");
        assert_eq!(
            &additive_frame
                .planes()
                .pop()
                .expect("additive plane")
                .data()[0..expected_additive.len()],
            expected_additive.as_slice(),
            "{format:?} additive"
        );
    }
}

#[test]
fn span_uses_config_alpha_fast_paths() {
    let mut transparent = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("transparent frame");
    transparent
        .visible_rows_mut(0)
        .expect("transparent rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120]);
        });
    PrimitiveDrawer::new(DrawConfig {
        blend: BlendMode::SourceOver,
        ..DrawConfig::default()
    })
    .apply(DrawArgs {
        frame: &mut transparent,
        primitives: &[DrawPrimitive::Rect {
            rect: RectI {
                x: 0,
                y: 0,
                width: 3,
                height: 1,
            },
            color: Rgba8 {
                r: 255,
                g: 0,
                b: 0,
                a: 0,
            },
            filled: true,
        }],
    })
    .expect("transparent source-over span");
    assert_eq!(
        &transparent
            .planes()
            .pop()
            .expect("transparent plane")
            .data()[0..12],
        &[10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120]
    );

    let mut opaque = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("opaque frame");
    opaque
        .visible_rows_mut(0)
        .expect("opaque rows")
        .for_each_row_mut(|_, mut row| row.data().fill(100));
    PrimitiveDrawer::new(DrawConfig {
        blend: BlendMode::SourceOver,
        ..DrawConfig::default()
    })
    .apply(DrawArgs {
        frame: &mut opaque,
        primitives: &[DrawPrimitive::Rect {
            rect: RectI {
                x: 0,
                y: 0,
                width: 2,
                height: 1,
            },
            color: Rgba8 {
                r: 1,
                g: 2,
                b: 3,
                a: 255,
            },
            filled: true,
        }],
    })
    .expect("opaque source-over span");
    assert_eq!(
        &opaque.planes().pop().expect("opaque plane").data()[0..8],
        &[3, 2, 1, 255, 3, 2, 1, 255]
    );
}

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

    assert_eq!(anti_alias_policy(), AntiAliasPolicy::Deferred);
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
