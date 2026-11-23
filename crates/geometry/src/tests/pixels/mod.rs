use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn pixel_sampling_and_writing_cover_supported_channel_orders() {
    for (format, expected) in [
        (FixtureFormat::Rgb3, [1, 2, 3, 0]),
        (FixtureFormat::Bgr3, [3, 2, 1, 0]),
        (FixtureFormat::Rgba, [1, 2, 3, 9]),
        (FixtureFormat::Bgra, [3, 2, 1, 9]),
    ] {
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(format)
        .build()
        .expect("frame");
        write_pixel(
            &mut frame,
            PointI { x: 0, y: 0 },
            PixelValue::rgba(1, 2, 3, 9),
        )
        .expect("write");

        let plane = frame.planes().pop().expect("plane");
        let len = if expected[3] == 0 { 3 } else { 4 };
        assert_eq!(&plane.data()[0..len], &expected[0..len]);
        assert_eq!(
            sample_pixel(&frame, PointI { x: 0, y: 0 }).expect("sample"),
            if len == 3 {
                PixelValue::rgb(1, 2, 3)
            } else {
                PixelValue::rgba(1, 2, 3, 9)
            }
        );
    }

    let mut luma = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("luma");
    write_pixel(&mut luma, PointI { x: 0, y: 0 }, PixelValue::luma(77)).expect("luma write");
    assert_eq!(
        sample_pixel(&luma, PointI { x: 0, y: 0 }).expect("luma sample"),
        PixelValue::luma(77)
    );
}

#[test]
fn pixel_write_preserves_alpha_when_value_does_not_specify_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    write_pixel(
        &mut frame,
        PointI { x: 0, y: 0 },
        PixelValue::rgba(10, 20, 30, 40),
    )
    .expect("initial write");
    write_pixel(&mut frame, PointI { x: 0, y: 0 }, PixelValue::rgb(1, 2, 3)).expect("rgb write");

    assert_eq!(
        sample_pixel(&frame, PointI { x: 0, y: 0 }).expect("sample"),
        PixelValue::rgba(1, 2, 3, 40)
    );
}

#[test]
fn unsupported_formats_and_negative_coordinates_return_typed_errors() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12");

    let err = sample_pixel(&frame, PointI { x: 0, y: 0 }).expect_err("NV12 sample should fail");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));

    let err =
        sample_pixel(&frame, PointI { x: -1, y: 0 }).expect_err("negative coordinate should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}
