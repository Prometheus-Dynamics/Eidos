use super::*;

#[test]
fn from_bytes_builds_frames_that_read_back_unchanged() {
    // NV12 checks multi-plane input: a full-size luma plane followed by the
    // interleaved half-size chroma plane.
    let cases = [
        (FourCc::R8, 7u32, 5u32, 7 * 5),
        (FourCc::RGB3, 7, 5, 7 * 5 * 3),
        (FourCc::NV12, 8, 6, 8 * 6 + 8 * 3),
    ];
    for (fourcc, width, height, len) in cases {
        let bytes: Vec<u8> = (0..len).map(|index| (index * 37 + 11) as u8).collect();
        let frame = from_bytes(fourcc, width, height, &bytes).expect("frame from bytes");
        let descriptor = frame.descriptor();
        assert_eq!((descriptor.width, descriptor.height), (width, height));
        assert_eq!(
            frame.to_visible_vec().expect("frame bytes"),
            bytes,
            "{fourcc:?}"
        );
    }
    assert!(from_bytes(FourCc::R8, 4, 3, &[0; 11]).is_err());
    assert!(from_bytes(FourCc::R8, 0, 3, &[]).is_err());
}

#[test]
fn allocate_uses_format_color_and_resized_like_keeps_source_metadata() {
    assert_eq!(
        allocate(FourCc::RGBA, 4, 2)
            .expect("rgba")
            .meta()
            .format
            .color,
        ColorSpace::Srgb
    );
    assert_eq!(
        allocate(FourCc::R8, 4, 2)
            .expect("luma")
            .meta()
            .format
            .color,
        ColorSpace::Unknown
    );
    assert!(allocate(FourCc::R8, 0, 2).is_err());

    let mut src = allocate(FourCc::BGR3, 6, 4).expect("source");
    src.meta_mut().timestamp = 42;
    src.meta_mut().format.color = ColorSpace::Unknown;
    let resized = allocate_resized_like(&src, 4, 6).expect("resized");
    let format = resized.meta().format;
    assert_eq!(format.code, FourCc::BGR3);
    assert_eq!(format.color, ColorSpace::Unknown);
    assert_eq!(
        (
            format.resolution.width.get(),
            format.resolution.height.get()
        ),
        (4, 6)
    );
    assert_eq!(resized.meta().timestamp, 42);

    let mask = allocate_mask(3, 2).expect("mask");
    assert_eq!(
        mask.as_frame().to_visible_vec().expect("mask bytes"),
        vec![0; 6]
    );
}
