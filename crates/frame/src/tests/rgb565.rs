use super::*;
use crate::rgb565::{
    Rgb565ByteOrder, Rgb565FramePacker, Rgb565Lut, pack_bgr3_row_bytes, pack_bgr3_row_u16,
    pack_bgra_row_bytes, pack_bgra_row_u16, pack_frame_bytes, pack_frame_row_bytes,
    pack_frame_row_u16, pack_frame_u16, pack_luma8, pack_r8_row_bytes, pack_r8_row_lut_bytes,
    pack_r8_row_lut_u16, pack_r8_row_u16, pack_rgb3_row_bytes, pack_rgb3_row_u16, pack_rgb888,
    pack_rgba_row_bytes, pack_rgba_row_u16, unpack_rgb565,
};

#[test]
fn scalar_pack_and_unpack_primaries() {
    assert_eq!(pack_rgb888(0, 0, 0), 0x0000);
    assert_eq!(pack_rgb888(255, 255, 255), 0xFFFF);
    assert_eq!(pack_rgb888(255, 0, 0), 0xF800);
    assert_eq!(pack_rgb888(0, 255, 0), 0x07E0);
    assert_eq!(pack_rgb888(0, 0, 255), 0x001F);

    assert_eq!(pack_luma8(0), 0x0000);
    assert_eq!(pack_luma8(255), 0xFFFF);
    assert_eq!(pack_luma8(0x80), pack_rgb888(0x80, 0x80, 0x80));

    assert_eq!(unpack_rgb565(0x0000), [0, 0, 0]);
    assert_eq!(unpack_rgb565(0xFFFF), [255, 255, 255]);
    assert_eq!(unpack_rgb565(0xF800), [255, 0, 0]);
    assert_eq!(unpack_rgb565(0x07E0), [0, 255, 0]);
    assert_eq!(unpack_rgb565(0x001F), [0, 0, 255]);
}

#[test]
fn byte_order_round_trip() {
    let px = pack_rgb888(0xF8, 0x04, 0x08); // 0xF821
    assert_eq!(px, 0xF821);
    assert_eq!(Rgb565ByteOrder::LittleEndian.to_bytes(px), [0x21, 0xF8]);
    assert_eq!(Rgb565ByteOrder::BigEndian.to_bytes(px), [0xF8, 0x21]);
    assert_eq!(Rgb565ByteOrder::LittleEndian.from_bytes([0x21, 0xF8]), px);
    assert_eq!(Rgb565ByteOrder::BigEndian.from_bytes([0xF8, 0x21]), px);
}

#[test]
fn luts_match_endpoints_and_grayscale_identity() {
    for y in 0u8..=255 {
        assert_eq!(Rgb565Lut::GRAYSCALE.lookup(y), pack_luma8(y));
    }
    assert_eq!(Rgb565Lut::HEAT.lookup(0), 0x0000);
    assert_eq!(Rgb565Lut::HEAT.lookup(255), 0xFFFF);
    assert_eq!(Rgb565Lut::HEAT.lookup(64), pack_rgb888(48, 0, 144));
    assert_eq!(Rgb565Lut::HEAT.lookup(128), pack_rgb888(200, 24, 32));
    assert_eq!(Rgb565Lut::HEAT.lookup(192), pack_rgb888(255, 168, 0));

    let mut custom_rgb = [[0u8; 3]; 256];
    custom_rgb[42] = [0x10, 0x80, 0xF0];
    let custom = Rgb565Lut::from_rgb8(&custom_rgb);
    assert_eq!(custom.lookup(42), pack_rgb888(0x10, 0x80, 0xF0));
    assert_eq!(custom.entries()[42], pack_rgb888(0x10, 0x80, 0xF0));
}

#[test]
fn row_packers_r8_rgb3_bgr3_rgba_bgra_be_and_le() {
    let r8 = [0u8, 64, 128, 255];
    let mut u16_out = [0u16; 4];
    let mut be_out = [0u8; 8];
    let mut le_out = [0u8; 8];

    pack_r8_row_u16(&r8, &mut u16_out).expect("r8 u16");
    pack_r8_row_bytes(&r8, Rgb565ByteOrder::BigEndian, &mut be_out).expect("r8 be");
    pack_r8_row_bytes(&r8, Rgb565ByteOrder::LittleEndian, &mut le_out).expect("r8 le");
    for i in 0..4 {
        assert_eq!(u16_out[i], pack_luma8(r8[i]));
        assert_eq!(&be_out[i * 2..i * 2 + 2], &u16_out[i].to_be_bytes());
        assert_eq!(&le_out[i * 2..i * 2 + 2], &u16_out[i].to_le_bytes());
    }

    pack_r8_row_lut_u16(&r8, &Rgb565Lut::HEAT, &mut u16_out).expect("r8 lut u16");
    pack_r8_row_lut_bytes(
        &r8,
        &Rgb565Lut::HEAT,
        Rgb565ByteOrder::BigEndian,
        &mut be_out,
    )
    .expect("r8 lut be");
    for i in 0..4 {
        assert_eq!(u16_out[i], Rgb565Lut::HEAT.lookup(r8[i]));
        assert_eq!(&be_out[i * 2..i * 2 + 2], &u16_out[i].to_be_bytes());
    }

    let rgb3 = [255, 0, 0, 0, 255, 0, 0, 0, 255, 16, 32, 48];
    pack_rgb3_row_u16(&rgb3, &mut u16_out).expect("rgb3 u16");
    assert_eq!(u16_out, [0xF800, 0x07E0, 0x001F, pack_rgb888(16, 32, 48)]);
    pack_rgb3_row_bytes(&rgb3, Rgb565ByteOrder::BigEndian, &mut be_out).expect("rgb3 be");
    assert_eq!(&be_out[0..6], &[0xF8, 0x00, 0x07, 0xE0, 0x00, 0x1F]);

    let bgr3 = [0, 0, 255, 0, 255, 0, 255, 0, 0, 48, 32, 16];
    let mut bgr_u16 = [0u16; 4];
    let mut bgr_le = [0u8; 8];
    pack_bgr3_row_u16(&bgr3, &mut bgr_u16).expect("bgr3 u16");
    pack_bgr3_row_bytes(&bgr3, Rgb565ByteOrder::LittleEndian, &mut bgr_le).expect("bgr3 le");
    assert_eq!(bgr_u16, u16_out);
    assert_eq!(&bgr_le[0..6], &[0x00, 0xF8, 0xE0, 0x07, 0x1F, 0x00]);

    let rgba = [255, 0, 0, 12, 0, 255, 0, 34, 0, 0, 255, 56, 16, 32, 48, 78];
    let mut rgba_u16 = [0u16; 4];
    let mut rgba_be = [0u8; 8];
    pack_rgba_row_u16(&rgba, &mut rgba_u16).expect("rgba u16");
    pack_rgba_row_bytes(&rgba, Rgb565ByteOrder::BigEndian, &mut rgba_be).expect("rgba be");
    assert_eq!(rgba_u16, u16_out);
    assert_eq!(rgba_be, be_out);

    let bgra = [0, 0, 255, 99, 0, 255, 0, 88, 255, 0, 0, 77, 48, 32, 16, 66];
    let mut bgra_u16 = [0u16; 4];
    let mut bgra_be = [0u8; 8];
    pack_bgra_row_u16(&bgra, &mut bgra_u16).expect("bgra u16");
    pack_bgra_row_bytes(&bgra, Rgb565ByteOrder::BigEndian, &mut bgra_be).expect("bgra be");
    assert_eq!(bgra_u16, u16_out);
    assert_eq!(bgra_be, be_out);
}

#[test]
fn row_packers_reject_mismatched_lengths() {
    let mut short_u16 = [0u16; 2];
    let mut short_bytes = [0u8; 3];
    assert!(pack_r8_row_u16(&[1, 2, 3], &mut short_u16).is_err());
    assert!(pack_r8_row_bytes(&[1, 2], Rgb565ByteOrder::BigEndian, &mut short_bytes).is_err());
    assert!(pack_rgb3_row_u16(&[1, 2, 3, 4], &mut short_u16).is_err());
    assert!(pack_rgba_row_u16(&[1, 2, 3], &mut short_u16).is_err());
}

#[test]
fn frame_packers_handle_padded_strides_and_formats() {
    // 3x2 R8 frame with stride 8 (5 padding bytes per row).
    let mut r8_frame = frame(FourCc::R8, 3, 2, 8);
    {
        let mut planes = r8_frame.write().expect("write");
        let data = &mut planes.plane(0).expect("plane").data;
        data[0..3].copy_from_slice(&[0, 128, 255]);
        data[3..8].fill(0xAA); // padding must be ignored
        data[8..11].copy_from_slice(&[64, 192, 32]);
        data[11..16].fill(0xBB);
    }

    let mut row_u16 = [0u16; 3];
    pack_frame_row_u16(&r8_frame, 1, Some(&Rgb565Lut::HEAT), &mut row_u16).expect("row u16");
    assert_eq!(
        row_u16,
        [
            Rgb565Lut::HEAT.lookup(64),
            Rgb565Lut::HEAT.lookup(192),
            Rgb565Lut::HEAT.lookup(32),
        ]
    );

    let mut row_be = [0u8; 6];
    pack_frame_row_bytes(&r8_frame, 0, Rgb565ByteOrder::BigEndian, None, &mut row_be)
        .expect("row be");
    assert_eq!(
        row_be,
        [
            0x00,
            0x00,
            pack_luma8(128).to_be_bytes()[0],
            pack_luma8(128).to_be_bytes()[1],
            0xFF,
            0xFF,
        ]
    );

    let mut full_u16 = [0u16; 6];
    pack_frame_u16(&r8_frame, None, &mut full_u16).expect("full u16");
    assert_eq!(
        full_u16,
        [
            pack_luma8(0),
            pack_luma8(128),
            pack_luma8(255),
            pack_luma8(64),
            pack_luma8(192),
            pack_luma8(32),
        ]
    );

    let mut full_le = [0u8; 12];
    pack_frame_bytes(
        &r8_frame,
        Rgb565ByteOrder::LittleEndian,
        Some(&Rgb565Lut::HEAT),
        &mut full_le,
    )
    .expect("full le");
    for (i, &val) in [0u8, 128, 255, 64, 192, 32].iter().enumerate() {
        assert_eq!(
            &full_le[i * 2..i * 2 + 2],
            &Rgb565Lut::HEAT.lookup(val).to_le_bytes()
        );
    }

    // RGB3 and RGBA frames.
    let rgb_frame = from_bytes(FourCc::RGB3, 2, 1, &[255, 0, 0, 0, 255, 0]).expect("rgb3");
    let mut rgb_out = [0u16; 2];
    pack_frame_u16(&rgb_frame, Some(&Rgb565Lut::HEAT), &mut rgb_out).expect("pack rgb3");
    assert_eq!(rgb_out, [0xF800, 0x07E0]);

    let rgba_frame =
        from_bytes(FourCc::RGBA, 2, 1, &[0, 0, 255, 255, 255, 255, 255, 0]).expect("rgba");
    let mut rgba_out = [0u8; 4];
    pack_frame_bytes(&rgba_frame, Rgb565ByteOrder::BigEndian, None, &mut rgba_out)
        .expect("pack rgba");
    assert_eq!(rgba_out, [0x00, 0x1F, 0xFF, 0xFF]);

    // Unsupported format (NV12) returns UnsupportedFormat.
    let nv12 = host_nv12(4, 4);
    let mut nv12_out = [0u16; 16];
    assert!(matches!(
        pack_frame_u16(&nv12, None, &mut nv12_out),
        Err(EidosError::UnsupportedFormat { fourcc }) if fourcc == FourCc::NV12
    ));

    // Pre-validated Rgb565FramePacker matches one-shot pack_frame_row_bytes.
    let packer = Rgb565FramePacker::new(&r8_frame).expect("packer");
    assert_eq!((packer.width(), packer.height()), (3, 2));
    let mut streamed = [0u8; 6];
    packer
        .pack_row_bytes(0, Rgb565ByteOrder::BigEndian, None, &mut streamed)
        .expect("streamed row");
    assert_eq!(streamed, row_be);
}

#[test]
fn pack_r8_row_bytes_matches_pack_luma8_for_all_256_values() {
    let all: Vec<u8> = (0u8..=255).collect();
    let mut be = [0u8; 512];
    let mut le = [0u8; 512];
    pack_r8_row_bytes(&all, Rgb565ByteOrder::BigEndian, &mut be).expect("all be");
    pack_r8_row_bytes(&all, Rgb565ByteOrder::LittleEndian, &mut le).expect("all le");
    for y in 0usize..256 {
        let want = pack_luma8(y as u8);
        assert_eq!(&be[y * 2..y * 2 + 2], &want.to_be_bytes(), "BE y={y}");
        assert_eq!(&le[y * 2..y * 2 + 2], &want.to_le_bytes(), "LE y={y}");
    }
}
