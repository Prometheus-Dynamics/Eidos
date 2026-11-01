//! Per-pixel color row kernels on the shared vector lanes: luma, luma range
//! masks, channel swaps, mask clears, mask merges, alpha premultiplication
//! and unpremultiplication, and color byte tables. Each matches its scalar
//! row byte for byte.

use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{F32x, I16x, I32Of, I32x, Map2, U8x, map2_row};

use super::vector_pixels::{
    PixelBlocks, in_range, load_packed, load_rgb, rec601_luma, run_pixel_blocks, store_packed,
};

/// Writes rounded Rec.601 luma for `width` pixels of `src` to `dst`, as
/// `packed_luma_rgb_rounded`, and returns the backend that ran.
pub(crate) fn rounded_luma_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        channels: PackedChannels,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let (rgb, _) = load_rgb::<V>(
                self.channels,
                &self.src[pixel * self.channels.bytes_per_pixel()..],
            );
            rec601_luma::<V, 128>(rgb).store(&mut self.dst[pixel..]);
        }
    }
    let width = row_pixels(channels, width, src.len()).min(dst.len());
    run_pixel_blocks(Row { channels, src, dst }, width)
}

/// Writes 255 where the truncated Rec.601 luma of a pixel lies in
/// `min..=max`, else 0, and returns the backend that ran. An empty range
/// selects nothing.
pub(crate) fn luma_range_mask_row(
    channels: PackedChannels,
    min: u8,
    max: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        channels: PackedChannels,
        min: u8,
        max: u8,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let (rgb, _) = load_rgb::<V>(
                self.channels,
                &self.src[pixel * self.channels.bytes_per_pixel()..],
            );
            let luma = rec601_luma::<V, 0>(rgb);
            in_range(luma, V::splat(self.min), V::splat(self.max)).store(&mut self.dst[pixel..]);
        }
    }
    let width = row_pixels(channels, width, src.len()).min(dst.len());
    if min > max {
        dst[..width].fill(0);
        return CvBackendKind::ScalarSpecialized;
    }
    run_pixel_blocks(
        Row {
            channels,
            min,
            max,
            src,
            dst,
        },
        width,
    )
}

/// Swaps bytes 0 and 2 of every pixel in place (RGB <-> BGR), keeping alpha.
pub(crate) fn swap_red_blue_in_place_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        channels: PackedChannels,
        row: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let pixels = &mut self.row[pixel * self.channels.bytes_per_pixel()..];
            let [c0, c1, c2, c3] = load_packed::<V>(self.channels, pixels);
            store_packed(self.channels, pixels, [c2, c1, c0, c3]);
        }
    }
    let width = row_pixels(channels, width, row.len());
    run_pixel_blocks(Row { channels, row }, width)
}

/// Clears red, green and blue where `mask` is zero, keeping alpha.
pub(crate) fn clear_unmasked_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        channels: PackedChannels,
        mask: &'a [u8],
        row: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let keep = V::load(&self.mask[pixel..]).eq_mask(V::splat(0)).not();
            let pixels = &mut self.row[pixel * self.channels.bytes_per_pixel()..];
            let [c0, c1, c2, c3] = load_packed::<V>(self.channels, pixels);
            store_packed(
                self.channels,
                pixels,
                [c0.and(keep), c1.and(keep), c2.and(keep), c3],
            );
        }
    }
    let width = row_pixels(channels, width, row.len()).min(mask.len());
    run_pixel_blocks(
        Row {
            channels,
            mask,
            row,
        },
        width,
    )
}

/// Premultiplies color by alpha in a four-channel row:
/// `(c * a + 127) / 255`, with the exact `x / 255 == (x + 1 + (x >> 8)) >> 8`
/// for `x < 65535`.
pub(crate) fn alpha_premultiply_row(width: usize, row: &mut [u8]) -> CvBackendKind {
    struct Row<'a>(&'a mut [u8]);
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let pixels = &mut self.0[pixel * 4..];
            let [c0, c1, c2, alpha] = V::load4(pixels);
            let alpha16 = alpha.widen();
            V::store4(
                [
                    premultiply(c0, alpha16),
                    premultiply(c1, alpha16),
                    premultiply(c2, alpha16),
                    alpha,
                ],
                pixels,
            );
        }
    }
    let width = width.min(row.len() / 4);
    run_pixel_blocks(Row(row), width)
}

#[inline(always)]
fn premultiply<V: U8x>(channel: V, alpha: [V::I16; 2]) -> V {
    let channel = channel.widen();
    V::narrow_sat([
        premultiply_i16(channel[0], alpha[0]),
        premultiply_i16(channel[1], alpha[1]),
    ])
}

/// Lanes hold `0..=255`; products are exact as unsigned 16-bit values.
#[inline(always)]
fn premultiply_i16<I: I16x>(channel: I, alpha: I) -> I {
    let low_byte = I::splat(0xFF);
    let x = channel.wrapping_mul(alpha).wrapping_add(I::splat(127));
    x.wrapping_add(I::splat(1))
        .wrapping_add(x.shr::<8>().and(low_byte))
        .shr::<8>()
        .and(low_byte)
}

/// Unpremultiplies color by alpha in a four-channel row, as the scalar
/// table: `min((c * 255 + a / 2) / a, 255)`, and `c` where `a == 0`.
///
/// The numerator is below 2^24 and the divisor at most 255, so the `f32`
/// quotient is correctly rounded and never reaches the next integer when
/// the exact quotient is below it; truncation floors it exactly.
pub(crate) fn alpha_unpremultiply_row(width: usize, row: &mut [u8]) -> CvBackendKind {
    struct Row<'a>(&'a mut [u8]);
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let pixels = &mut self.0[pixel * 4..];
            let [c0, c1, c2, alpha] = V::load4(pixels);
            let wide_alpha = alpha.widen();
            V::store4(
                [
                    unpremultiply::<V>(c0, wide_alpha),
                    unpremultiply::<V>(c1, wide_alpha),
                    unpremultiply::<V>(c2, wide_alpha),
                    alpha,
                ],
                pixels,
            );
        }
    }
    let width = width.min(row.len() / 4);
    run_pixel_blocks(Row(row), width)
}

#[inline(always)]
fn unpremultiply<V: U8x>(channel: V, alpha: [V::I16; 2]) -> V {
    let channel = channel.widen();
    V::narrow_sat([
        unpremultiply_half::<V>(channel[0], alpha[0]),
        unpremultiply_half::<V>(channel[1], alpha[1]),
    ])
}

#[inline(always)]
fn unpremultiply_half<V: U8x>(channel: V::I16, alpha: V::I16) -> V::I16 {
    let (channel, alpha) = (channel.widen(), alpha.widen());
    I16x::narrow_sat([
        unpremultiply_quarter::<V>(channel[0], alpha[0]),
        unpremultiply_quarter::<V>(channel[1], alpha[1]),
    ])
}

#[inline(always)]
fn unpremultiply_quarter<V: U8x>(channel: I32Of<V>, alpha: I32Of<V>) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    let quotient = channel
        .wrapping_mul(k(255))
        .wrapping_add(alpha.shr::<1>())
        .to_f32()
        .div(alpha.max(k(1)).to_f32())
        .to_i32_trunc()
        .min(k(255));
    I32x::select(alpha.eq_mask(k(0)), channel, quotient)
}

/// Maps every color byte of a packed row through `table` in place, keeping
/// alpha, and returns the backend that ran.
pub(crate) fn color_table_row(
    channels: PackedChannels,
    table: &[u8; 256],
    width: usize,
    row: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        alpha: bool,
        table: &'a [u8; 256],
        row: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            if self.alpha {
                let pixels = &mut self.row[pixel * 4..];
                let [c0, c1, c2, alpha] = V::load4(pixels);
                V::store4(
                    [
                        c0.lookup256(self.table),
                        c1.lookup256(self.table),
                        c2.lookup256(self.table),
                        alpha,
                    ],
                    pixels,
                );
            } else {
                // Every byte of a three-channel row is a color byte.
                let bytes = &mut self.row[pixel * 3..];
                for part in bytes[..3 * V::LANES].chunks_exact_mut(V::LANES) {
                    V::load(part).lookup256(self.table).store(part);
                }
            }
        }
    }
    let width = width.min(row.len() / channels.bytes_per_pixel());
    run_pixel_blocks(
        Row {
            alpha: channels.bytes_per_pixel() == 4,
            table,
            row,
        },
        width,
    )
}

/// Writes 255 where the luma byte of a `YUYV` pixel (every other byte) lies
/// in `min..=max`, else 0, and returns the backend that ran. An empty range
/// selects nothing.
pub(crate) fn yuyv_luma_range_mask_row(
    min: u8,
    max: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        min: u8,
        max: u8,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let [luma, _] = V::load2(&self.src[pixel * 2..]);
            in_range(luma, V::splat(self.min), V::splat(self.max)).store(&mut self.dst[pixel..]);
        }
    }
    let width = width.min(src.len() / 2).min(dst.len());
    if min > max {
        dst[..width].fill(0);
        return CvBackendKind::ScalarSpecialized;
    }
    run_pixel_blocks(Row { min, max, src, dst }, width)
}

/// Pixels of a `bytes_per_pixel` row that fit both `width` and `len` bytes.
fn row_pixels(channels: PackedChannels, width: usize, len: usize) -> usize {
    width.min(len / channels.bytes_per_pixel())
}

#[derive(Clone, Copy)]
struct Or;

impl Map2 for Or {
    #[inline(always)]
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V {
        lhs.or(rhs)
    }
}

/// Writes `first | second` to `dst` over their common length.
pub(crate) fn or_masks_row(first: &[u8], second: &[u8], dst: &mut [u8]) -> CvBackendKind {
    map2_row(Or, first, second, dst)
}

/// ORs `src` into `dst` over their common length.
pub(crate) fn or_mask_into_row(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Row<'a> {
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl PixelBlocks for Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let dst = &mut self.dst[pixel..];
            V::load(dst).or(V::load(&self.src[pixel..])).store(dst);
        }
    }
    let width = src.len().min(dst.len());
    run_pixel_blocks(Row { src, dst }, width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb8;

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    fn widths() -> impl Iterator<Item = usize> {
        (0..70).chain([257, 1000])
    }

    /// Bytes mixing both extremes with a spread of values, plus slack past
    /// the row.
    fn row_bytes(len: usize, seed: usize) -> Vec<u8> {
        (0..len + 7)
            .map(|index| match (index + seed) % 13 {
                0 => 0,
                6 => 255,
                _ => (index * 97 + seed * 31 + 13) as u8,
            })
            .collect()
    }

    fn rgb_at(channels: PackedChannels, pixel: &[u8]) -> Rgb8 {
        eidos_frame::read_rgb8(pixel, channels)
    }

    #[test]
    fn vector_luma_rows_match_the_scalar_formulas_for_every_layout_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.convert_to_luma",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.color.convert_to_luma", daedalus_accel::Backend::Rvv),
                (
                    "eidos.color.convert_to_luma",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.convert_to_luma",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.convert_to_luma",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.color.threshold_color", daedalus_accel::Backend::Rvv),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for channels in LAYOUTS {
                    let bpp = channels.bytes_per_pixel();
                    for width in widths() {
                        let src = row_bytes(width * bpp, width);
                        let mut rounded = vec![0xAA; width + 3];
                        rounded_luma_row(channels, width, &src, &mut rounded);
                        for (min, max) in
                            [(64, 192), (0, 255), (0, 0), (255, 255), (100, 100), (9, 3)]
                        {
                            let mut mask = vec![0xAA; width + 3];
                            luma_range_mask_row(channels, min, max, width, &src, &mut mask);
                            for (x, pixel) in src.chunks_exact(bpp).take(width).enumerate() {
                                let rgb = rgb_at(channels, pixel);
                                let luma = eidos_frame::rgb8_luma(rgb);
                                let expected = if (min..=max).contains(&luma) { 255 } else { 0 };
                                assert_eq!(mask[x], expected, "{channels:?} width={width} x={x}");
                            }
                            assert_eq!(&mask[width..], &[0xAA; 3]);
                        }
                        for (x, pixel) in src.chunks_exact(bpp).take(width).enumerate() {
                            let rgb = rgb_at(channels, pixel);
                            assert_eq!(
                                rounded[x],
                                eidos_frame::packed_luma_rgb_rounded(rgb.r, rgb.g, rgb.b),
                                "{channels:?} width={width} x={x}"
                            );
                        }
                        assert_eq!(&rounded[width..], &[0xAA; 3]);
                    }
                }
            },
        );
    }

    #[test]
    fn vector_luma_covers_every_rgb_value() {
        let src: Vec<u8> = (0u32..1 << 24)
            .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
            .collect();
        let width = 1 << 24;
        let mut rounded = vec![0; width];
        let mut mask = vec![0; width];
        rounded_luma_row(PackedChannels::Rgb, width, &src, &mut rounded);
        luma_range_mask_row(PackedChannels::Rgb, 64, 192, width, &src, &mut mask);
        for (pixel, (&rounded, &mask)) in src.chunks_exact(3).zip(rounded.iter().zip(&mask)) {
            let luma = eidos_frame::packed_luma_rgb(pixel[0], pixel[1], pixel[2]);
            assert_eq!(
                rounded,
                eidos_frame::packed_luma_rgb_rounded(pixel[0], pixel[1], pixel[2])
            );
            assert_eq!(mask, if (64..=192).contains(&luma) { 255 } else { 0 });
        }
    }

    #[test]
    fn vector_in_place_rows_match_the_scalar_forms_for_every_layout_and_tail() {
        for channels in LAYOUTS {
            let bpp = channels.bytes_per_pixel();
            for width in widths() {
                let original = row_bytes(width * bpp, width + 1);
                let mask = row_bytes(width, width + 2);

                let mut swapped = original.clone();
                swap_red_blue_in_place_row(channels, width, &mut swapped);
                let mut expected = original.clone();
                for pixel in expected[..width * bpp].chunks_exact_mut(bpp) {
                    pixel.swap(0, 2);
                }
                assert_eq!(swapped, expected, "swap {channels:?} width={width}");

                let mut cleared = original.clone();
                clear_unmasked_row(channels, width, &mask, &mut cleared);
                let mut expected = original.clone();
                for (pixel, &mask) in expected[..width * bpp].chunks_exact_mut(bpp).zip(&mask) {
                    if mask == 0 {
                        pixel[..3].fill(0);
                    }
                }
                assert_eq!(cleared, expected, "clear {channels:?} width={width}");
            }
        }
    }

    #[test]
    fn vector_premultiply_matches_the_scalar_rounding_for_every_color_and_alpha() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.alpha_premultiply",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.color.alpha_premultiply",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.color.alpha_premultiply",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.alpha_premultiply",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.alpha_premultiply",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let src: Vec<u8> = (0u32..1 << 16)
                    .flat_map(|v| [(v >> 8) as u8, v as u8, (v >> 3) as u8, (v >> 8) as u8])
                    .chain(row_bytes(4 * 69, 3))
                    .collect();
                let pixels = src.len() / 4;
                for width in widths().chain([pixels]) {
                    let width = width.min(pixels);
                    let mut row = src.clone();
                    alpha_premultiply_row(width, &mut row);
                    let mut expected = src.clone();
                    for pixel in expected.chunks_exact_mut(4).take(width) {
                        let alpha = u16::from(pixel[3]);
                        for channel in &mut pixel[..3] {
                            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
                        }
                    }
                    assert!(row == expected, "width={width}");
                }
            },
        );
    }

    #[test]
    fn vector_mask_or_rows_match_scalar_or_at_every_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.color.merge_masks", daedalus_accel::Backend::Neon32),
                ("eidos.color.merge_masks", daedalus_accel::Backend::Rvv),
                ("eidos.color.merge_masks", daedalus_accel::Backend::Neon64),
                ("eidos.color.merge_masks", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.merge_masks", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for width in widths() {
                    let (first, second, third) = (
                        row_bytes(width, 1),
                        row_bytes(width, 5),
                        row_bytes(width, 9),
                    );
                    let mut merged = vec![0xAA; width];
                    or_masks_row(&first[..width], &second[..width], &mut merged);
                    or_mask_into_row(&third[..width], &mut merged);
                    let expected: Vec<u8> = (0..width)
                        .map(|x| first[x] | second[x] | third[x])
                        .collect();
                    assert_eq!(merged, expected, "width={width}");
                }
            },
        );
    }

    #[test]
    fn vector_unpremultiply_matches_the_scalar_table_for_every_color_and_alpha() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.alpha_unpremultiply",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.color.alpha_unpremultiply",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.color.alpha_unpremultiply",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.alpha_unpremultiply",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.alpha_unpremultiply",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let src: Vec<u8> = (0u32..1 << 16)
                    .flat_map(|v| [(v >> 8) as u8, v as u8, (v >> 3) as u8, (v >> 8) as u8])
                    .chain((0u32..1 << 16).flat_map(|v| [v as u8, (v >> 8) as u8, 255, v as u8]))
                    .chain(row_bytes(4 * 69, 3))
                    .collect();
                let pixels = src.len() / 4;
                for width in widths().chain([pixels]) {
                    let width = width.min(pixels);
                    let mut row = src.clone();
                    alpha_unpremultiply_row(width, &mut row);
                    let mut expected = src.clone();
                    eidos_frame::alpha_unpremultiply_packed_row(
                        PackedChannels::Rgba,
                        width,
                        &mut expected,
                    );
                    assert!(row == expected, "width={width}");
                }
            },
        );
    }

    /// Lanes against the scalar table on 1080p rows, interleaved; the
    /// minimum of each is printed. `cargo test --release -- --ignored`.
    #[test]
    #[ignore = "timing"]
    #[allow(clippy::print_stdout, reason = "the timing report")]
    fn time_unpremultiply_lanes_against_the_scalar_table() {
        let width = 1920;
        let src = row_bytes(4 * width, 7);
        let mut row = src.clone();
        let mut best = [u128::MAX; 2];
        for _ in 0..200 {
            for (route, best) in best.iter_mut().enumerate() {
                let start = std::time::Instant::now();
                for _ in 0..16 {
                    row.copy_from_slice(&src);
                    let row = core::hint::black_box(&mut row);
                    if route == 0 {
                        eidos_frame::alpha_unpremultiply_packed_row(
                            PackedChannels::Rgba,
                            width,
                            row,
                        );
                    } else {
                        alpha_unpremultiply_row(width, row);
                    }
                    core::hint::black_box(&row[..]);
                }
                *best = (*best).min(start.elapsed().as_nanos() / 16);
            }
        }
        println!("unpremultiply ns/row: scalar {} lanes {}", best[0], best[1]);
    }

    #[test]
    fn vector_color_table_rows_match_the_scalar_table_for_every_layout_and_tail() {
        let lut: [u8; 256] = core::array::from_fn(|v| (v as u8).wrapping_mul(167) ^ 0x5A);
        for channels in LAYOUTS {
            let bpp = channels.bytes_per_pixel();
            for width in widths().chain([256]) {
                let original = row_bytes(width * bpp, width);
                let mut row = original.clone();
                color_table_row(channels, &lut, width, &mut row);
                let mut expected = original.clone();
                super::super::adjust_row_with_lut(channels, width, &mut expected, &lut);
                assert_eq!(row, expected, "{channels:?} width={width}");
            }
        }
    }

    #[test]
    fn vector_yuyv_luma_mask_matches_the_strided_scalar_row_at_every_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.color.threshold_color", daedalus_accel::Backend::Rvv),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.threshold_color",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in widths() {
                    let src = row_bytes(width * 2, width);
                    for (min, max) in [(64, 192), (0, 255), (0, 0), (255, 255), (100, 100), (9, 3)]
                    {
                        let mut mask = vec![0xAA; width + 3];
                        yuyv_luma_range_mask_row(min, max, width, &src, &mut mask);
                        let mut expected = vec![0xAA; width + 3];
                        eidos_frame::range_mask_strided_u8_row(
                            min,
                            max,
                            2,
                            width,
                            &src,
                            &mut expected,
                        )
                        .expect("scalar row");
                        assert_eq!(mask, expected, "width={width} range={min}..={max}");
                    }
                }
            },
        );
    }
}
