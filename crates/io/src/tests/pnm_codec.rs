use super::*;

fn visible_bytes(frame: &FrameLease) -> Vec<u8> {
    let descriptor = frame.descriptor();
    let row_bytes = visible_row_bytes(
        descriptor.width,
        FrameFormatClass::from_fourcc(descriptor.fourcc),
    )
    .expect("row bytes");
    let mut out = Vec::new();
    for row in frame
        .visible_rows(0)
        .expect("rows")
        .iter()
        .take(descriptor.height as usize)
    {
        out.extend_from_slice(&row.data()[..row_bytes]);
    }
    out
}

#[test]
pub(super) fn decodes_binary_and_ascii_8bit_pgm_alike() {
    let raw = decode_pnm(b"P5\n3 2\n255\n\x00\x01\x02\x03\x04\xff").expect("P5");
    let plain = decode_pnm(b"P2\n# comment\n3 2\n255\n0 1 2\n3 4 255\n").expect("P2");

    assert_eq!(raw.kind, PnmKind::Pgm);
    assert_eq!(raw.encoding, PnmEncoding::Binary);
    assert_eq!(plain.encoding, PnmEncoding::Ascii);
    assert_eq!(raw.max_value, 255);
    assert_eq!(raw.frame.descriptor().fourcc, FourCc::R8);
    assert_eq!(visible_bytes(&raw.frame), [0, 1, 2, 3, 4, 255]);
    assert_eq!(visible_bytes(&plain.frame), visible_bytes(&raw.frame));
}

#[test]
pub(super) fn decodes_16bit_samples_into_little_endian_frames() {
    let pgm = decode_pnm(b"P5\n2 1\n65535\n\x01\x02\xff\xfe").expect("P5 16-bit");
    assert_eq!(pgm.frame.descriptor().fourcc, FourCc::R16);
    assert_eq!(pgm.max_value, 65535);
    assert_eq!(visible_bytes(&pgm.frame), [0x02, 0x01, 0xfe, 0xff]);

    let ppm = decode_pnm(b"P3 1 1 1023 1 512 1023").expect("P3 16-bit");
    assert_eq!(ppm.kind, PnmKind::Ppm);
    assert_eq!(ppm.frame.descriptor().fourcc, FourCc::RG48);
    assert_eq!(ppm.max_value, 1023);
    assert_eq!(visible_bytes(&ppm.frame), [1, 0, 0, 2, 0xff, 0x03]);
}

#[test]
pub(super) fn round_trips_every_encoding_and_depth() {
    let cases: [(&[u8], FourCc); 4] = [
        (b"P5\n2 2\n255\n\x01\x02\x03\x04", FourCc::R8),
        (b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06", FourCc::RGB3),
        (b"P5\n2 1\n65535\n\x12\x34\xab\xcd", FourCc::R16),
        (
            b"P6\n1 1\n65535\n\x00\x01\x02\x03\x04\x05",
            FourCc::RG48,
        ),
    ];
    for (bytes, fourcc) in cases {
        let decoded = decode_pnm(bytes).expect("decode");
        assert_eq!(decoded.frame.descriptor().fourcc, fourcc);
        for encoding in [PnmEncoding::Binary, PnmEncoding::Ascii] {
            let encoded = encode_pnm(&decoded.frame, encoding).expect("encode");
            let again = decode_pnm(&encoded).expect("decode again");
            assert_eq!(again.encoding, encoding);
            assert_eq!(again.frame.descriptor().fourcc, fourcc);
            assert_eq!(visible_bytes(&again.frame), visible_bytes(&decoded.frame));
        }
        assert_eq!(
            encode_pnm(&decoded.frame, PnmEncoding::Binary).expect("encode"),
            bytes
        );
    }
}

#[test]
pub(super) fn encodes_bgra_as_rgb_and_skips_stride_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("frame");
    frame.planes_mut().pop().expect("plane").data()[..8]
        .copy_from_slice(&[3, 2, 1, 9, 6, 5, 4, 9]);

    let encoded = encode_pnm(&frame, PnmEncoding::Binary).expect("encode");
    assert_eq!(encoded, b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06");
    let plain = encode_pnm(&frame, PnmEncoding::Ascii).expect("encode");
    assert_eq!(plain, b"P3\n2 1\n255\n1 2 3 4 5 6\n");
}

#[test]
pub(super) fn ascii_lines_stay_within_seventy_characters() {
    let frame = decode_pnm(&[b"P5\n40 1\n255\n".as_slice(), &[200u8; 40]].concat())
        .expect("decode")
        .frame;
    let encoded = encode_pnm(&frame, PnmEncoding::Ascii).expect("encode");
    let text = std::str::from_utf8(&encoded).expect("ascii");
    assert!(text.lines().all(|line| line.len() <= 70));
    assert_eq!(
        visible_bytes(&decode_pnm(&encoded).expect("decode").frame),
        [200u8; 40]
    );
}

#[test]
pub(super) fn reader_and_writer_stream_concatenated_images() {
    let first = decode_pnm(b"P5\n1 1\n255\n\x07").expect("first").frame;
    let second = decode_pnm(b"P2 2 1 255 8 9").expect("second").frame;
    let mut stream = Vec::new();
    write_pnm(&first, PnmEncoding::Binary, &mut stream).expect("write first");
    write_pnm(&second, PnmEncoding::Ascii, &mut stream).expect("write second");

    let mut reader = std::io::BufReader::new(stream.as_slice());
    let a = read_pnm(&mut reader).expect("read first");
    let b = read_pnm(&mut reader).expect("read second");
    assert_eq!(visible_bytes(&a.frame), [7]);
    assert_eq!(visible_bytes(&b.frame), [8, 9]);
    assert!(read_pnm(&mut reader).is_err());
}

#[test]
pub(super) fn rejects_malformed_images() {
    let cases: [&[u8]; 9] = [
        b"P4\n1 1\n\x00",
        b"P5\n1 1\n0\n\x00",
        b"P5\n1 1\n65536\n\x00\x00",
        b"P5\n0 1\n255\n",
        b"P5\n2 1\n255\n\x00",
        b"P5\n1 1\n15\n\x10",
        b"P2\n2 1\n255\n1",
        b"P2\n1 1\n15\n16",
        b"P5\n1 1\n255\n\x00trailing",
    ];
    for bytes in cases {
        assert!(
            matches!(
                decode_pnm(bytes),
                Err(EidosError::InvalidFrameDescriptor { .. })
            ),
            "{:?} should be rejected",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
pub(super) fn encoder_rejects_formats_without_a_pnm_form() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(eidos_test_fixtures::FixtureFormat::Nv12)
    .build()
    .expect("frame");
    assert!(matches!(
        encode_pnm(&frame, PnmEncoding::Binary),
        Err(EidosError::UnsupportedFormat {
            fourcc: FourCc::NV12
        })
    ));
}
