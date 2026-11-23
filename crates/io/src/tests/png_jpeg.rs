use super::*;

fn visible_bytes(frame: &FrameLease) -> Vec<u8> {
    let descriptor = frame.descriptor();
    let row_bytes = visible_row_bytes(
        descriptor.width,
        FrameFormatClass::from_fourcc(descriptor.fourcc),
    )
    .expect("row bytes");
    frame
        .visible_rows(0)
        .expect("rows")
        .iter()
        .take(descriptor.height as usize)
        .flat_map(|row| row.data()[..row_bytes].to_vec())
        .collect()
}

#[cfg(feature = "png")]
mod png_codec {
    use super::*;

    fn frame(fourcc: FourCc, width: u32, height: u32) -> FrameLease {
        let len = visible_row_bytes(width, FrameFormatClass::from_fourcc(fourcc)).expect("row")
            * height as usize;
        let bytes: Vec<u8> = (0..len).map(|i| (i * 37 + 5) as u8).collect();
        eidos_frame::from_bytes(fourcc, width, height, &bytes).expect("frame")
    }

    #[test]
    fn round_trips_every_encodable_format() {
        for (fourcc, decoded_as) in [
            (FourCc::R8, FourCc::R8),
            (FourCc::GREY, FourCc::R8),
            (FourCc::R16, FourCc::R16),
            (FourCc::RGB3, FourCc::RGB3),
            (FourCc::RGBA, FourCc::RGBA),
            (FourCc::RG48, FourCc::RG48),
        ] {
            let src = frame(fourcc, 5, 3);
            let encoded = encode_png(&src).expect("encode");
            let decoded = decode_png(&encoded).expect("decode");
            assert_eq!(decoded.descriptor().fourcc, decoded_as, "{fourcc}");
            assert_eq!(visible_bytes(&decoded), visible_bytes(&src), "{fourcc}");
            let mut reader = encoded.as_slice();
            let read = read_png(&mut reader).expect("read");
            assert_eq!(visible_bytes(&read), visible_bytes(&src), "{fourcc}");
        }
    }

    #[test]
    fn bgr_orders_are_written_as_rgb() {
        for (bgr, rgb, bytes_per_pixel) in [
            (FourCc::BGR3, FourCc::RGB3, 3),
            (FourCc::BGRA, FourCc::RGBA, 4),
            (FourCc::BG48, FourCc::RG48, 6),
        ] {
            let src = frame(bgr, 4, 2);
            let decoded = decode_png(&encode_png(&src).expect("encode")).expect("decode");
            assert_eq!(decoded.descriptor().fourcc, rgb);
            let sample = if bytes_per_pixel == 6 { 2 } else { 1 };
            let mut expected = visible_bytes(&src);
            for pixel in expected.chunks_exact_mut(bytes_per_pixel) {
                for byte in 0..sample {
                    pixel.swap(byte, 2 * sample + byte);
                }
            }
            assert_eq!(visible_bytes(&decoded), expected, "{bgr}");
        }
    }

    #[test]
    fn writes_only_visible_pixels_of_padded_frames() {
        let mut padded = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .stride_padding(5)
        .build()
        .expect("frame");
        padded.write().expect("write").plane(0).expect("plane").data[..16]
            .copy_from_slice(&[1, 2, 3, 9, 9, 9, 9, 9, 4, 5, 6, 9, 9, 9, 9, 9]);
        let decoded = decode_png(&encode_png(&padded).expect("encode")).expect("decode");
        assert_eq!(visible_bytes(&decoded), [1, 2, 3, 4, 5, 6]);
    }

    fn png_bytes(
        width: u32,
        height: u32,
        color: ::png::ColorType,
        depth: ::png::BitDepth,
        palette: Option<&[u8]>,
        data: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = ::png::Encoder::new(&mut out, width, height);
        encoder.set_color(color);
        encoder.set_depth(depth);
        if let Some(palette) = palette {
            encoder.set_palette(palette.to_vec());
        }
        let mut writer = encoder.write_header().expect("header");
        writer.write_image_data(data).expect("data");
        writer.finish().expect("finish");
        out
    }

    #[test]
    fn expands_palettes_low_bit_grey_and_grey_alpha() {
        let palette = png_bytes(
            2,
            1,
            ::png::ColorType::Indexed,
            ::png::BitDepth::Eight,
            Some(&[10, 20, 30, 40, 50, 60]),
            &[1, 0],
        );
        let frame = decode_png(&palette).expect("palette");
        assert_eq!(frame.descriptor().fourcc, FourCc::RGB3);
        assert_eq!(visible_bytes(&frame), [40, 50, 60, 10, 20, 30]);

        // Two 4-bit grey pixels in one byte, scaled to 8 bits.
        let low_bit = png_bytes(
            2,
            1,
            ::png::ColorType::Grayscale,
            ::png::BitDepth::Four,
            None,
            &[0xF0],
        );
        let frame = decode_png(&low_bit).expect("low bit");
        assert_eq!(frame.descriptor().fourcc, FourCc::R8);
        assert_eq!(visible_bytes(&frame), [255, 0]);

        let grey_alpha = png_bytes(
            1,
            1,
            ::png::ColorType::GrayscaleAlpha,
            ::png::BitDepth::Eight,
            None,
            &[77, 200],
        );
        let frame = decode_png(&grey_alpha).expect("grey alpha");
        assert_eq!(frame.descriptor().fourcc, FourCc::RGBA);
        assert_eq!(visible_bytes(&frame), [77, 77, 77, 200]);

        let rgba16 = png_bytes(
            1,
            1,
            ::png::ColorType::Rgba,
            ::png::BitDepth::Sixteen,
            None,
            &[0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0],
        );
        let frame = decode_png(&rgba16).expect("rgba16");
        assert_eq!(frame.descriptor().fourcc, FourCc::RGBA);
        assert_eq!(visible_bytes(&frame), [0x12, 0x56, 0x9A, 0xDE]);
    }

    #[test]
    fn rejects_bad_input_and_unencodable_formats() {
        assert!(decode_png(b"\x89PNG\r\n\x1a\nnot really").is_err());
        let nv12 = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(eidos_test_fixtures::FixtureFormat::Nv12)
        .build()
        .expect("frame");
        assert!(matches!(
            encode_png(&nv12),
            Err(EidosError::UnsupportedFormat {
                fourcc: FourCc::NV12
            })
        ));
    }
}

#[cfg(feature = "jpeg")]
mod jpeg_codec {
    use super::*;

    const GREY: &[u8] = include_bytes!("data/grey_16x8.jpg");
    const RGB: &[u8] = include_bytes!("data/rgb_blocks_16x8.jpg");

    #[test]
    fn decodes_grey_jpeg_to_r8() {
        let frame = decode_jpeg(GREY).expect("grey");
        assert_eq!(frame.descriptor().fourcc, FourCc::R8);
        assert_eq!(
            (frame.descriptor().width, frame.descriptor().height),
            (16, 8)
        );
        // The fixture is a horizontal ramp of 16 per column (quality 95).
        for (i, value) in visible_bytes(&frame).iter().enumerate() {
            let expected = (i % 16 * 16) as i32;
            assert!((i32::from(*value) - expected).abs() <= 8, "{i}: {value}");
        }
    }

    #[test]
    fn decodes_colour_jpeg_to_rgb3() {
        let cols = [[200, 30, 40], [20, 180, 60], [30, 40, 210], [240, 240, 240]];
        let mut reader = RGB;
        let frame = read_jpeg(&mut reader).expect("rgb");
        assert_eq!(frame.descriptor().fourcc, FourCc::RGB3);
        let pixels = visible_bytes(&frame);
        for (i, pixel) in pixels.chunks_exact(3).enumerate() {
            let (x, y) = (i % 16, i / 16);
            // Block centres only: edges ring a little.
            if !matches!(x, 2..=5 | 10..=13) || !matches!(y, 1..=2 | 5..=6) {
                continue;
            }
            let expected = cols[x / 8 + 2 * (y / 4)];
            for (got, want) in pixel.iter().zip(expected) {
                assert!((i32::from(*got) - want).abs() <= 10, "({x}, {y}) {pixel:?}");
            }
        }
    }

    #[test]
    fn rejects_bad_jpeg() {
        assert!(decode_jpeg(b"\xFF\xD8\xFF garbage").is_err());
        assert!(decode_jpeg(&GREY[..GREY.len() / 2]).is_err());
    }
}
