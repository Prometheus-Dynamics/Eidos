use super::super::color_math::{
    EncodedHsvTables, rgb_to_encoded_hsv_tables, rgb_to_encoded_hsv_with_tables,
};
use crate::{EidosResult, Rgb8};
use eidos_core::EidosError;
use eidos_frame::PackedChannels;

pub(super) fn transform(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let tables = rgb_to_encoded_hsv_tables();
    // Same-layout and same-order alpha changes already have tight shared row
    // kernels. Keep those established paths and specialize only the eight
    // cross-order layouts that otherwise carry runtime offsets per pixel.
    match (src_channels, dst_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            transform_layout::<3, 0, 1, 2, 0, false, 3, 2, 1, 0, 0, false>(width, src, dst, tables)
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            transform_layout::<3, 0, 1, 2, 0, false, 4, 2, 1, 0, 3, true>(width, src, dst, tables)
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            transform_layout::<3, 2, 1, 0, 0, false, 3, 0, 1, 2, 0, false>(width, src, dst, tables)
        }
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            transform_layout::<3, 2, 1, 0, 0, false, 4, 0, 1, 2, 3, true>(width, src, dst, tables)
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            transform_layout::<4, 0, 1, 2, 3, true, 3, 2, 1, 0, 0, false>(width, src, dst, tables)
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            transform_layout::<4, 0, 1, 2, 3, true, 4, 2, 1, 0, 3, true>(width, src, dst, tables)
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            transform_layout::<4, 2, 1, 0, 3, true, 3, 0, 1, 2, 0, false>(width, src, dst, tables)
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            transform_layout::<4, 2, 1, 0, 3, true, 4, 0, 1, 2, 3, true>(width, src, dst, tables)
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            transform_existing_path(src_channels, dst_channels, width, src, dst, tables)
        }
    }
}

fn transform_existing_path(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    tables: EncodedHsvTables,
) -> EidosResult<()> {
    super::transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, |rgb| {
        rgb_to_encoded_hsv_with_tables(rgb, tables)
    })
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
    tables: EncodedHsvTables,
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
            let converted = rgb_to_encoded_hsv_with_tables(
                Rgb8 {
                    r: src_pixel[SRC_R],
                    g: src_pixel[SRC_G],
                    b: src_pixel[SRC_B],
                },
                tables,
            );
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
