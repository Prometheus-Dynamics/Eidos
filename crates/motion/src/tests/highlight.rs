use super::*;
use eidos_core::EidosError;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn motion_highlighter_applies_mask_to_packed_frame_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });

    MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 8, b: 7 },
    })
    .apply(HighlightMotionArgs {
        frame: &mut frame,
        mask: &mask,
    })
    .expect("highlight");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..9], &[0; 9]);
    assert_eq!(&plane.data()[9..11], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[11..14], &[0, 0, 0]);
    assert_eq!(&plane.data()[14..17], &[7, 8, 9]);
    assert_eq!(&plane.data()[17..20], &[0, 0, 0]);
    assert_eq!(&plane.data()[20..22], &[0xA5, 0xA5]);
}

#[test]
fn motion_highlighter_rejects_read_only_overlay_destination() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .read_only()
    .build()
    .expect("frame");
    let mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    let err = MotionHighlighter::new(HighlightMotionConfig::default())
        .apply(HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        })
        .expect_err("read-only frame should fail");

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn motion_highlighter_supports_draw_aligned_additive_blend() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 30]));

    let mut mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|_, mut row| row.data()[0] = 255);

    let alignment = draw_blend_alignment();
    assert_eq!(alignment.additive, MotionHighlightBlendMode::Additive);

    MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 8, b: 7 },
    })
    .apply_with_blend(
        HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        },
        alignment.additive,
    )
    .expect("highlight");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[19, 28, 37]);
}
