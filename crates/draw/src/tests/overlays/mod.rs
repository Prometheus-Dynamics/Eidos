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
