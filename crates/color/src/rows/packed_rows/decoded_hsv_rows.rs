use super::super::color_math::{encoded_hsv_to_rgb, encoded_hsv_to_rgb_direct_hue};
use crate::EidosResult;
use eidos_core::EidosError;
use eidos_frame::PackedChannels;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
enum DecodedHsvRoute {
    DirectHue,
    IndexedTableHue,
    StaticTableHue,
}

pub(super) fn transform(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    match route(src_channels, dst_channels) {
        DecodedHsvRoute::DirectHue => {
            super::transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, |hsv| {
                encoded_hsv_to_rgb_direct_hue(hsv.r, hsv.g, hsv.b)
            })
        }
        DecodedHsvRoute::IndexedTableHue => super::transform_packed_rgb_rows_same_layout_indexed(
            src_channels,
            width,
            src,
            dst,
            |hsv| encoded_hsv_to_rgb(hsv.r, hsv.g, hsv.b),
        ),
        DecodedHsvRoute::StaticTableHue => {
            transform_static_table_hue(src_channels, dst_channels, width, src, dst)
        }
    }
}

fn route(src_channels: PackedChannels, dst_channels: PackedChannels) -> DecodedHsvRoute {
    match (src_channels, dst_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb)
        | (PackedChannels::Bgr, PackedChannels::Bgr)
        | (PackedChannels::Rgb, PackedChannels::Rgba)
        | (PackedChannels::Bgr, PackedChannels::Bgra)
        | (PackedChannels::Rgba, PackedChannels::Rgb)
        | (PackedChannels::Bgra, PackedChannels::Bgr) => DecodedHsvRoute::DirectHue,
        (PackedChannels::Rgba, PackedChannels::Rgba)
        | (PackedChannels::Bgra, PackedChannels::Bgra) => DecodedHsvRoute::IndexedTableHue,
        _ => DecodedHsvRoute::StaticTableHue,
    }
}

fn transform_static_table_hue(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    match (src_channels, dst_channels) {
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            transform_layout::<3, 0, 1, 2, 0, false, 3, 2, 1, 0, 0, false>(width, src, dst)
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            transform_layout::<3, 0, 1, 2, 0, false, 4, 2, 1, 0, 3, true>(width, src, dst)
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            transform_layout::<3, 2, 1, 0, 0, false, 3, 0, 1, 2, 0, false>(width, src, dst)
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            transform_layout::<3, 2, 1, 0, 0, false, 4, 0, 1, 2, 3, true>(width, src, dst)
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            transform_layout::<4, 0, 1, 2, 3, true, 3, 2, 1, 0, 0, false>(width, src, dst)
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            transform_layout::<4, 0, 1, 2, 3, true, 4, 2, 1, 0, 3, true>(width, src, dst)
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            transform_layout::<4, 2, 1, 0, 3, true, 3, 0, 1, 2, 0, false>(width, src, dst)
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            transform_layout::<4, 2, 1, 0, 3, true, 4, 0, 1, 2, 3, true>(width, src, dst)
        }
        _ => unreachable!("non-static HSV-to-RGB route reached static dispatcher"),
    }
}

fn transform_layout<
    const SRC_BPP: usize,
    const SRC_R: usize,
    const SRC_G: usize,
    const SRC_B: usize,
    const SRC_A: usize,
    const SRC_HAS_ALPHA: bool,
    const DST_BPP: usize,
    const DST_R: usize,
    const DST_G: usize,
    const DST_B: usize,
    const DST_A: usize,
    const DST_HAS_ALPHA: bool,
>(
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        for (src_pixel, dst_pixel) in src_row
            .data()
            .chunks_exact(SRC_BPP)
            .zip(dst_row.data().chunks_exact_mut(DST_BPP))
            .take(width)
        {
            let converted =
                encoded_hsv_to_rgb(src_pixel[SRC_R], src_pixel[SRC_G], src_pixel[SRC_B]);
            dst_pixel[DST_R] = converted.r;
            dst_pixel[DST_G] = converted.g;
            dst_pixel[DST_B] = converted.b;
            if DST_HAS_ALPHA {
                dst_pixel[DST_A] = if SRC_HAS_ALPHA { src_pixel[SRC_A] } else { 255 };
            }
        }
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoded_hsv_route_set_covers_six_direct_two_indexed_and_eight_static_pairs() {
        const CHANNELS: [PackedChannels; 4] = [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ];
        let mut direct = 0;
        let mut indexed = 0;
        let mut static_table = 0;

        for src in CHANNELS {
            for dst in CHANNELS {
                match route(src, dst) {
                    DecodedHsvRoute::DirectHue => direct += 1,
                    DecodedHsvRoute::IndexedTableHue => indexed += 1,
                    DecodedHsvRoute::StaticTableHue => static_table += 1,
                }
            }
        }

        assert_eq!((direct, indexed, static_table), (6, 2, 8));
    }

    #[test]
    fn decoded_hsv_static_route_set_is_exactly_the_cross_order_pairs() {
        const CHANNELS: [PackedChannels; 4] = [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ];
        const STATIC: [(PackedChannels, PackedChannels); 8] = [
            (PackedChannels::Rgb, PackedChannels::Bgr),
            (PackedChannels::Rgb, PackedChannels::Bgra),
            (PackedChannels::Bgr, PackedChannels::Rgb),
            (PackedChannels::Bgr, PackedChannels::Rgba),
            (PackedChannels::Rgba, PackedChannels::Bgr),
            (PackedChannels::Rgba, PackedChannels::Bgra),
            (PackedChannels::Bgra, PackedChannels::Rgb),
            (PackedChannels::Bgra, PackedChannels::Rgba),
        ];

        for src in CHANNELS {
            for dst in CHANNELS {
                assert_eq!(
                    route(src, dst) == DecodedHsvRoute::StaticTableHue,
                    STATIC.contains(&(src, dst)),
                    "unexpected static HSV-to-RGB route for {src:?}->{dst:?}"
                );
            }
        }
    }
}
