use super::*;
use eidos_core::{EidosError, FrameLease, Rgba8};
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

#[test]
fn motion_highlighter_blend_modes_match_packed_layout_oracles() {
    let pixels = [
        Rgba8 {
            r: 10,
            g: 20,
            b: 30,
            a: 40,
        },
        Rgba8 {
            r: 100,
            g: 110,
            b: 120,
            a: 130,
        },
        Rgba8 {
            r: 200,
            g: 210,
            b: 220,
            a: 230,
        },
        Rgba8 {
            r: 250,
            g: 245,
            b: 240,
            a: 235,
        },
    ];
    let color = HighlightColor {
        r: 20,
        g: 30,
        b: 40,
    };
    let mask = highlight_mask();

    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            let mut frame = packed_frame(format, &pixels);
            MotionHighlighter::new(HighlightMotionConfig { color })
                .apply_with_blend(
                    HighlightMotionArgs {
                        frame: &mut frame,
                        mask: &mask,
                    },
                    blend,
                )
                .expect("highlight");

            assert_eq!(
                visible_packed_bytes(&frame, format, 2, 2),
                highlight_oracle_bytes(format, &pixels, color, blend),
                "format {format:?} blend {blend:?}"
            );
        }
    }
}

fn packed_frame(format: FixtureFormat, pixels: &[Rgba8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(format)
    .stride_padding(3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let bpp = packed_bpp(format);
            for x in 0..2 {
                let pixel = pixels[y * 2 + x];
                let start = x * bpp;
                encode_pixel(format, pixel, &mut row.data()[start..start + bpp]);
            }
        });
    frame
}

fn highlight_mask() -> eidos_core::MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = if y == 0 { 255 } else { 0 };
            row.data()[1] = if y == 0 { 0 } else { 255 };
        });
    mask
}

fn visible_packed_bytes(
    frame: &FrameLease,
    format: FixtureFormat,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let bpp = packed_bpp(format);
    let row_bytes = width * bpp;
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let mut out = Vec::with_capacity(row_bytes * height);
    for y in 0..height {
        out.extend_from_slice(&plane.data()[y * stride..y * stride + row_bytes]);
    }
    out
}

fn highlight_oracle_bytes(
    format: FixtureFormat,
    pixels: &[Rgba8],
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * packed_bpp(format));
    for (index, &pixel) in pixels.iter().enumerate() {
        let highlighted = index == 0 || index == 3;
        let pixel = if highlighted {
            highlight_pixel_oracle(pixel, color, blend)
        } else {
            pixel
        };
        let start = out.len();
        out.resize(start + packed_bpp(format), 0);
        encode_pixel(format, pixel, &mut out[start..]);
    }
    out
}

fn highlight_pixel_oracle(
    pixel: Rgba8,
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> Rgba8 {
    match blend {
        MotionHighlightBlendMode::Replace => Rgba8 {
            r: color.r,
            g: color.g,
            b: color.b,
            a: pixel.a,
        },
        MotionHighlightBlendMode::SourceOver => Rgba8 {
            r: ((u16::from(pixel.r) + u16::from(color.r)) / 2) as u8,
            g: ((u16::from(pixel.g) + u16::from(color.g)) / 2) as u8,
            b: ((u16::from(pixel.b) + u16::from(color.b)) / 2) as u8,
            a: pixel.a,
        },
        MotionHighlightBlendMode::Additive => Rgba8 {
            r: pixel.r.saturating_add(color.r),
            g: pixel.g.saturating_add(color.g),
            b: pixel.b.saturating_add(color.b),
            a: pixel.a,
        },
    }
}

fn encode_pixel(format: FixtureFormat, pixel: Rgba8, dst: &mut [u8]) {
    match format {
        FixtureFormat::Rgb3 => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b]),
        FixtureFormat::Bgr3 => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r]),
        FixtureFormat::Rgba => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]),
        FixtureFormat::Bgra => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]),
        _ => unreachable!("test only uses packed color formats"),
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    match format {
        FixtureFormat::Rgb3 | FixtureFormat::Bgr3 => 3,
        FixtureFormat::Rgba | FixtureFormat::Bgra => 4,
        _ => unreachable!("test only uses packed color formats"),
    }
}
