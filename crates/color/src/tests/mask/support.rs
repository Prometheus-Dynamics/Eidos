use super::*;
use eidos_core::FrameLease;
use eidos_frame::{FrameFormatClass, PackedChannels};

pub(super) fn write_packed_pixels(frame: &mut FrameLease, pixels: &[Rgb8]) {
    let channels = match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed color, got {other:?}"),
    };
    let bpp = channels.bytes_per_pixel();
    let mut next = pixels.iter();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for chunk in row.data().chunks_exact_mut(bpp) {
                let pixel = next.next().expect("pixel");
                match channels {
                    PackedChannels::Rgb | PackedChannels::Rgba => {
                        chunk[0] = pixel.r;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.b;
                    }
                    PackedChannels::Bgr | PackedChannels::Bgra => {
                        chunk[0] = pixel.b;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.r;
                    }
                }
                if bpp == 4 {
                    chunk[3] = 77;
                }
            }
        });
    assert!(next.next().is_none(), "too many source pixels");
}

pub(super) fn rgb_matches_any_range(rgb: Rgb8, config: &ColorMaskConfig) -> bool {
    let ColorMaskConfig::RgbRanges(ranges) = config else {
        panic!("expected RGB ranges");
    };
    ranges.iter().any(|(min, max)| {
        (min.r..=max.r).contains(&rgb.r)
            && (min.g..=max.g).contains(&rgb.g)
            && (min.b..=max.b).contains(&rgb.b)
    })
}

pub(super) fn mask_visible_pixels(mask: &eidos_core::MaskFrame) -> Vec<u8> {
    let rows = mask.as_frame().visible_rows(0).expect("rows");
    let mut pixels = Vec::with_capacity(rows.row_bytes() * rows.len());
    for y in 0..rows.len() {
        pixels.extend_from_slice(rows.row(y).expect("row").data());
    }
    pixels
}

pub(super) fn assert_mask_padding(
    mask: &eidos_core::MaskFrame,
    visible_row_bytes: usize,
    height: usize,
    padding: usize,
) {
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride + visible_row_bytes;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}
