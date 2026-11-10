use super::*;
use eidos_core::HeatMapFrame;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn mask_overlay_draws_only_masked_pixels_with_blending() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().fill(100));
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|_, mut row| row.data()[1] = 255);

    MaskOverlay::new(
        Rgba8 {
            r: 200,
            g: 0,
            b: 0,
            a: 128,
        },
        DrawConfig {
            blend: BlendMode::SourceOver,
            ..DrawConfig::default()
        },
    )
    .apply(MaskOverlayArgs {
        frame: &mut frame,
        mask: &mask,
    })
    .expect("overlay");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[100, 100, 100]);
    assert_eq!(&plane.data()[3..6], &[150, 50, 50]);
}

#[test]
fn prepared_mask_overlay_window_matches_direct_overlay() {
    let mut direct = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("direct");
    let mut prepared = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("prepared");
    direct
        .visible_rows_mut(0)
        .expect("direct rows")
        .for_each_row_mut(|_, mut row| row.data().fill(100));
    prepared
        .visible_rows_mut(0)
        .expect("prepared rows")
        .for_each_row_mut(|_, mut row| row.data().fill(100));
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 255]));

    let config = DrawConfig {
        blend: BlendMode::SourceOver,
        ..DrawConfig::default()
    };
    let color = Rgba8 {
        r: 200,
        g: 0,
        b: 0,
        a: 128,
    };
    MaskOverlay::new(color, config)
        .apply(MaskOverlayArgs {
            frame: &mut direct,
            mask: &mask,
        })
        .expect("direct overlay");
    MaskOverlay::new(color, config)
        .apply_prepared(PreparedMaskOverlayArgs {
            frame: &mut prepared,
            mask: &mask,
            window: PreparedOverlayWindow::from_mask(&mask),
        })
        .expect("prepared overlay");

    assert_eq!(prepared.planes()[0].data(), direct.planes()[0].data());
}

#[test]
fn mask_overlay_uses_config_alpha_fast_paths() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[255, 255]));

    let mut transparent = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("transparent frame");
    transparent
        .visible_rows_mut(0)
        .expect("transparent rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80]);
        });
    MaskOverlay::new(
        Rgba8 {
            r: 255,
            g: 0,
            b: 0,
            a: 0,
        },
        DrawConfig {
            blend: BlendMode::SourceOver,
            ..DrawConfig::default()
        },
    )
    .apply(MaskOverlayArgs {
        frame: &mut transparent,
        mask: &mask,
    })
    .expect("transparent overlay");
    let plane = transparent.planes().pop().expect("transparent plane");
    assert_eq!(&plane.data()[0..8], &[10, 20, 30, 40, 50, 60, 70, 80]);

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
    MaskOverlay::new(
        Rgba8 {
            r: 1,
            g: 2,
            b: 3,
            a: 255,
        },
        DrawConfig {
            blend: BlendMode::SourceOver,
            ..DrawConfig::default()
        },
    )
    .apply(MaskOverlayArgs {
        frame: &mut opaque,
        mask: &mask,
    })
    .expect("opaque overlay");
    let plane = opaque.planes().pop().expect("opaque plane");
    assert_eq!(&plane.data()[0..8], &[3, 2, 1, 255, 3, 2, 1, 255]);
}

#[test]
fn mask_overlay_blend_modes_match_expected_packed_layouts() {
    for (format, expected_replace, expected_additive) in [
        (
            FixtureFormat::Rgb3,
            vec![9, 8, 7, 20, 30, 40, 9, 8, 7],
            vec![15, 30, 45, 20, 30, 40, 35, 50, 65],
        ),
        (
            FixtureFormat::Bgr3,
            vec![7, 8, 9, 40, 30, 20, 7, 8, 9],
            vec![45, 30, 15, 40, 30, 20, 65, 50, 35],
        ),
        (
            FixtureFormat::Rgba,
            vec![9, 8, 7, 96, 20, 30, 40, 50, 9, 8, 7, 96],
            vec![15, 30, 45, 255, 20, 30, 40, 50, 35, 50, 65, 255],
        ),
        (
            FixtureFormat::Bgra,
            vec![7, 8, 9, 96, 40, 30, 20, 50, 7, 8, 9, 96],
            vec![45, 30, 15, 255, 40, 30, 20, 50, 65, 50, 35, 255],
        ),
    ] {
        let mut mask = FrameFixture::new(FixtureSize {
            width: 3,
            height: 1,
        })
        .build_mask()
        .expect("mask");
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("mask rows")
            .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[255, 0, 255]));

        let mut replace_frame = overlay_test_frame(format);
        MaskOverlay::new(
            Rgba8 {
                r: 9,
                g: 8,
                b: 7,
                a: 96,
            },
            DrawConfig {
                blend: BlendMode::Replace,
                ..DrawConfig::default()
            },
        )
        .apply(MaskOverlayArgs {
            frame: &mut replace_frame,
            mask: &mask,
        })
        .expect("replace overlay");
        assert_eq!(
            &replace_frame.planes().pop().expect("replace plane").data()[0..expected_replace.len()],
            expected_replace.as_slice(),
            "{format:?} replace"
        );

        let mut additive_frame = overlay_test_frame(format);
        MaskOverlay::new(
            Rgba8 {
                r: 10,
                g: 20,
                b: 30,
                a: 128,
            },
            DrawConfig {
                blend: BlendMode::Additive,
                ..DrawConfig::default()
            },
        )
        .apply(MaskOverlayArgs {
            frame: &mut additive_frame,
            mask: &mask,
        })
        .expect("additive overlay");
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
fn mask_overlay_preserves_padding_on_one_column_frames() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("frame rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..3].copy_from_slice(match y {
                0 => &[10, 20, 30],
                1 => &[100, 80, 60],
                2 => &[30, 40, 50],
                _ => &[200, 220, 240],
            });
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 4,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = if y == 1 || y == 3 { 255 } else { 0 };
        });

    MaskOverlay::new(
        Rgba8 {
            r: 200,
            g: 0,
            b: 40,
            a: 128,
        },
        DrawConfig {
            blend: BlendMode::SourceOver,
            ..DrawConfig::default()
        },
    )
    .apply(MaskOverlayArgs {
        frame: &mut frame,
        mask: &mask,
    })
    .expect("one-column mask overlay");

    let expected_rows = [[10, 20, 30], [150, 40, 50], [30, 40, 50], [200, 110, 140]];
    let plane = frame.planes().pop().expect("frame plane");
    let stride = plane.stride();
    for (y, expected) in expected_rows.iter().enumerate() {
        assert_eq!(
            &plane.data()[y * stride..y * stride + 3],
            expected,
            "row {y}"
        );
        assert_eq!(
            &plane.data()[y * stride + 3..y * stride + stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
}

#[test]
fn frame_overlay_composites_into_caller_destination() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("src rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..4].copy_from_slice(&[200, 0, 0, 128]);
            row.data()[4..8].copy_from_slice(&[0, 0, 255, 255]);
        });
    let overlay = OverlayFrame::try_from_frame(src).expect("overlay frame");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("dst");
    dst.visible_rows_mut(0)
        .expect("dst rows")
        .for_each_row_mut(|_, mut row| row.data().fill(100));

    FrameOverlay::new(DrawConfig {
        blend: BlendMode::SourceOver,
        ..DrawConfig::default()
    })
    .apply(FrameOverlayArgs {
        src: &overlay,
        dst: &mut dst,
    })
    .expect("overlay");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[50, 50, 150]);
    assert_eq!(&plane.data()[3..6], &[255, 0, 0]);
}

#[test]
fn frame_overlay_blend_modes_match_expected_mixed_layouts() {
    crate::accel::conform_scalar(
        &[
            "eidos.draw.overlay_frame",
            "eidos.draw.overlay_frame_replace",
            "eidos.draw.overlay_frame_source_over",
        ],
        || {
            let src = OverlayFrame::try_from_frame(overlay_test_frame(FixtureFormat::Bgr3))
                .expect("same-layout source");
            let mut same_layout_dst = overlay_test_frame(FixtureFormat::Bgr3);
            same_layout_dst
                .visible_rows_mut(0)
                .expect("same-layout rows")
                .for_each_row_mut(|_, mut row| row.data().fill(1));
            FrameOverlay::new(DrawConfig {
                blend: BlendMode::SourceOver,
                ..DrawConfig::default()
            })
            .apply(FrameOverlayArgs {
                src: &src,
                dst: &mut same_layout_dst,
            })
            .expect("same-layout source-over overlay");
            assert_eq!(
                &same_layout_dst
                    .planes()
                    .pop()
                    .expect("same-layout plane")
                    .data()[0..9],
                &[30, 20, 10, 40, 30, 20, 50, 40, 30]
            );

            let src = OverlayFrame::try_from_frame(overlay_test_frame(FixtureFormat::Bgr3))
                .expect("opaque packed source");
            let mut source_over_dst = overlay_test_frame(FixtureFormat::Rgba);
            FrameOverlay::new(DrawConfig {
                blend: BlendMode::SourceOver,
                ..DrawConfig::default()
            })
            .apply(FrameOverlayArgs {
                src: &src,
                dst: &mut source_over_dst,
            })
            .expect("source-over overlay");
            assert_eq!(
                &source_over_dst
                    .planes()
                    .pop()
                    .expect("source-over plane")
                    .data()[0..12],
                &[10, 20, 30, 255, 20, 30, 40, 255, 30, 40, 50, 255]
            );

            let src = OverlayFrame::try_from_frame(overlay_test_frame(FixtureFormat::Rgba))
                .expect("alpha packed source");
            let mut replace_dst = overlay_test_frame(FixtureFormat::Bgr3);
            FrameOverlay::new(DrawConfig {
                blend: BlendMode::Replace,
                ..DrawConfig::default()
            })
            .apply(FrameOverlayArgs {
                src: &src,
                dst: &mut replace_dst,
            })
            .expect("replace overlay");
            assert_eq!(
                &replace_dst.planes().pop().expect("replace plane").data()[0..9],
                &[30, 20, 10, 40, 30, 20, 50, 40, 30]
            );

            let mut additive_dst = overlay_test_frame(FixtureFormat::Bgra);
            FrameOverlay::new(DrawConfig {
                blend: BlendMode::Additive,
                ..DrawConfig::default()
            })
            .apply(FrameOverlayArgs {
                src: &src,
                dst: &mut additive_dst,
            })
            .expect("additive overlay");
            assert_eq!(
                &additive_dst.planes().pop().expect("additive plane").data()[0..12],
                &[35, 23, 12, 255, 48, 36, 24, 255, 62, 49, 37, 255]
            );
        },
    );
}

#[test]
fn prepared_frame_overlay_window_matches_direct_overlay() {
    let src = OverlayFrame::try_from_frame(overlay_test_frame(FixtureFormat::Rgba))
        .expect("overlay source");
    let mut direct = overlay_test_frame(FixtureFormat::Bgr3);
    let mut prepared = overlay_test_frame(FixtureFormat::Bgr3);
    let config = DrawConfig {
        blend: BlendMode::Additive,
        ..DrawConfig::default()
    };

    FrameOverlay::new(config)
        .apply(FrameOverlayArgs {
            src: &src,
            dst: &mut direct,
        })
        .expect("direct overlay");
    FrameOverlay::new(config)
        .apply_prepared(PreparedFrameOverlayArgs {
            src: &src,
            dst: &mut prepared,
            window: PreparedOverlayWindow::from_overlay_frame(&src),
        })
        .expect("prepared overlay");

    assert_eq!(prepared.planes()[0].data(), direct.planes()[0].data());
}

#[test]
fn heatmap_drawer_colorizes_r8_heatmap_into_packed_frame() {
    let mut heatmap_frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("heatmap");
    heatmap_frame
        .visible_rows_mut(0)
        .expect("heat rows")
        .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[0, 128, 255]));
    let heatmap = HeatMapFrame::try_from_frame(heatmap_frame).expect("heatmap wrapper");
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");

    HeatMapDrawer::new(HeatMapStyle::default(), DrawConfig::default())
        .apply(HeatMapDrawArgs {
            frame: &mut frame,
            heatmap: &heatmap,
        })
        .expect("draw heatmap");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 255]);
    assert_eq!(&plane.data()[3..6], &[128, 0, 127]);
    assert_eq!(&plane.data()[6..9], &[255, 0, 0]);
}

#[test]
fn heatmap_drawer_supports_grayscale_window() {
    let drawer = HeatMapDrawer::new(
        HeatMapStyle {
            color_map: HeatMapColorMap::Grayscale,
            min_value: 50,
            max_value: 150,
            alpha: 200,
        },
        DrawConfig::default(),
    );

    assert_eq!(
        drawer.color_for_value(100),
        Rgba8 {
            r: 127,
            g: 127,
            b: 127,
            a: 200,
        }
    );
}

#[test]
fn label_map_drawer_pseudo_colors_nonzero_labels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    let labels = [0, 1, 2];
    let drawer = LabelMapDrawer::new(LabelMapStyle::default(), DrawConfig::default());
    let label_one = drawer.color_for_label(1).expect("label color");
    let label_two = drawer.color_for_label(2).expect("label color");

    LabelMapDrawer::new(LabelMapStyle::default(), DrawConfig::default())
        .apply(LabelMapDrawArgs {
            frame: &mut frame,
            labels: LabelMapView {
                labels: &labels,
                width: 3,
                height: 1,
            },
        })
        .expect("label map");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(
        &plane.data()[3..6],
        &[label_one.r, label_one.g, label_one.b]
    );
    assert_eq!(
        &plane.data()[6..9],
        &[label_two.r, label_two.g, label_two.b]
    );
}

#[test]
fn label_map_drawer_can_color_background_label() {
    let style = LabelMapStyle {
        background: Some(Rgba8 {
            r: 1,
            g: 2,
            b: 3,
            a: 255,
        }),
        ..LabelMapStyle::default()
    };

    assert_eq!(
        LabelMapDrawer::new(style, DrawConfig::default()).color_for_label(0),
        style.background
    );
}

fn overlay_test_frame(format: FixtureFormat) -> eidos_core::FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(format)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| match format {
            FixtureFormat::Rgb3 => row
                .data()
                .copy_from_slice(&[10, 20, 30, 20, 30, 40, 30, 40, 50]),
            FixtureFormat::Bgr3 => row
                .data()
                .copy_from_slice(&[30, 20, 10, 40, 30, 20, 50, 40, 30]),
            FixtureFormat::Rgba => row
                .data()
                .copy_from_slice(&[10, 20, 30, 40, 20, 30, 40, 50, 30, 40, 50, 60]),
            FixtureFormat::Bgra => row
                .data()
                .copy_from_slice(&[30, 20, 10, 40, 40, 30, 20, 50, 50, 40, 30, 60]),
            _ => panic!("unexpected overlay test format {format:?}"),
        });
    frame
}

#[test]
fn heatmap_colors_saturate_at_the_ends_of_any_range() {
    let gray = |min_value, max_value, value| {
        HeatMapDrawer::new(
            HeatMapStyle {
                color_map: HeatMapColorMap::Grayscale,
                min_value,
                max_value,
                alpha: 255,
            },
            DrawConfig::default(),
        )
        .color_for_value(value)
        .r
    };
    // A range starting at 255 holds one value: everything maps to its start.
    for value in [0, 1, 128, 254, 255] {
        assert_eq!(gray(255, 255, value), 0, "min 255, value {value}");
        assert_eq!(gray(255, 3, value), 0, "min 255 max 3, value {value}");
    }
    // Values past the range's end saturate instead of wrapping.
    assert_eq!(gray(50, 60, 60), 255);
    assert_eq!(gray(50, 60, 61), 255);
    assert_eq!(gray(50, 60, 200), 255);
    assert_eq!(gray(100, 101, 255), 255);
    assert_eq!(gray(7, 7, 9), 255);
    assert_eq!(gray(50, 60, 55), 127);
    assert_eq!(gray(50, 60, 10), 0);
    assert_eq!(gray(0, 255, 77), 77);
}
