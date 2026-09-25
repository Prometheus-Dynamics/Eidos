use super::*;

fn formatted_luma_frame(
    format: FixtureFormat,
    width: usize,
    height: usize,
    padding: usize,
    pixels: &[u8],
) -> LumaFrame {
    assert_eq!(pixels.len(), width * height);
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(padding)
    .build()
    .expect("luma frame");
    frame
        .visible_rows_mut(0)
        .expect("visible rows")
        .for_each_row_mut(|y, mut row| {
            let start = y * width;
            row.data()[..width].copy_from_slice(&pixels[start..start + width]);
        });
    LumaFrame::from_frame_unchecked(frame)
}

fn stretch_oracle(value: u8, low: u8, high: u8) -> u8 {
    let low = i32::from(low);
    let range = i32::from(high) - low;
    (((i32::from(value) - low) * 255 + range / 2) / range).clamp(0, 255) as u8
}

#[test]
fn exact_affine_and_lut_fallback_match_r8_and_grey_with_padding() {
    const WIDTH: usize = 16;
    const HEIGHT: usize = 2;
    const PADDING: usize = 11;
    let pixels =
        std::array::from_fn::<_, { WIDTH * HEIGHT }, _>(|index| ((index * 29 + 7) & 0xff) as u8);

    for (low, high, expects_affine) in [(32, 224, true), (10, 67, false)] {
        for format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut frame = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
            let mut op = ContrastStretch::new(ContrastStretchConfig { low, high });
            assert_eq!(op.exact_affine.is_some(), expects_affine);
            if high - low == 192 {
                let affine = op.exact_affine.expect("range 192 affine");
                assert_eq!(affine.multiplier, 340);
                assert!((128..=131).contains(&affine.bias));
            }
            op.apply(LumaInPlaceArgs { frame: &mut frame })
                .expect("contrast stretch");
            let expected = pixels
                .iter()
                .map(|&value| stretch_oracle(value, low, high))
                .collect::<Vec<_>>();
            assert_eq!(
                visible_luma_bytes(frame.as_frame(), WIDTH, HEIGHT),
                expected
            );
            assert_luma_padding(frame.as_frame(), WIDTH, HEIGHT, 0xA5);
        }
    }
}

#[test]
fn exact_affine_route_preserves_validation_before_identity_or_config_handling() {
    let mut read_only = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .pattern(FixturePattern::Checkerboard {
            tile: 1,
            low: 0,
            high: u8::MAX,
        })
        .read_only()
        .build()
        .expect("read-only luma"),
    );
    let error = ContrastStretch::new(ContrastStretchConfig {
        low: 0,
        high: u8::MAX,
    })
    .apply(LumaInPlaceArgs {
        frame: &mut read_only,
    })
    .expect_err("identity must validate writability");
    assert!(matches!(error, EidosError::FrameNotWritable { .. }));

    let mut writable = luma_frame(2, 1, 3, &[0, u8::MAX]);
    let error = ContrastStretch::new(ContrastStretchConfig { low: 17, high: 17 })
        .apply(LumaInPlaceArgs {
            frame: &mut writable,
        })
        .expect_err("invalid contrast range");
    assert!(matches!(error, EidosError::InvalidFrameDescriptor { .. }));
}

#[cfg(feature = "rayon")]
#[test]
fn exact_affine_route_matches_between_serial_and_rayon_with_padding() {
    const WIDTH: usize = 512;
    const HEIGHT: usize = 256;
    const PADDING: usize = 19;
    let pixels = (0..WIDTH * HEIGHT)
        .map(|index| ((index * 73 + index / WIDTH * 31) & 0xff) as u8)
        .collect::<Vec<_>>();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let rayon_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("rayon pool");

    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut serial = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        let mut parallel = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        serial_pool
            .install(|| {
                ContrastStretch::new(ContrastStretchConfig { low: 32, high: 224 })
                    .apply(LumaInPlaceArgs { frame: &mut serial })
            })
            .expect("serial contrast");
        rayon_pool
            .install(|| {
                ContrastStretch::new(ContrastStretchConfig { low: 32, high: 224 }).apply(
                    LumaInPlaceArgs {
                        frame: &mut parallel,
                    },
                )
            })
            .expect("rayon contrast");
        assert_eq!(
            visible_luma_bytes(serial.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel.as_frame(), WIDTH, HEIGHT)
        );
        assert_luma_padding(serial.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}
