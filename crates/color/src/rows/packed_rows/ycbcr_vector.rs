//! BT.601 full-range RGB <-> YCbCr on the shared vector lanes.
//!
//! The arithmetic is the reference 16.16 fixed-point form of
//! [`rgb_to_ycbcr`](super::rgb_to_ycbcr) and
//! [`ycbcr_to_rgb`](super::ycbcr_to_rgb), lane by lane, so every backend is
//! byte-identical to the scalar rows.

use eidos_frame::vector::{I32Of, I32x, Map3I32, U8x};

#[derive(Clone, Copy)]
pub(super) struct RgbToYcbcr;

#[derive(Clone, Copy)]
pub(super) struct YcbcrToRgb;

impl Map3I32 for RgbToYcbcr {
    #[inline(always)]
    fn map<V: U8x>(self, rgb: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        [
            dot::<V>(rgb, 0, [19_595, 38_470, 7_471]),
            dot::<V>(rgb, 8_388_608, [-11_059, -21_709, 32_768]),
            dot::<V>(rgb, 8_388_608, [32_768, -27_439, -5_329]),
        ]
    }
}

/// `(base + 32_768 + r * cr + g * cg + b * cb) >> 16`. A function rather
/// than a closure so it always inlines into the `target_feature` entry.
#[inline(always)]
fn dot<V: U8x>([r, g, b]: [I32Of<V>; 3], base: i32, [cr, cg, cb]: [i32; 3]) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    k(base + 32_768)
        .wrapping_add(r.wrapping_mul(k(cr)))
        .wrapping_add(g.wrapping_mul(k(cg)))
        .wrapping_add(b.wrapping_mul(k(cb)))
        .shr::<16>()
}

impl Map3I32 for YcbcrToRgb {
    #[inline(always)]
    fn map<V: U8x>(self, [y, cb, cr]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let k = I32Of::<V>::splat;
        let base = y.shl::<16>().wrapping_add(k(32_768));
        let cb = cb.wrapping_sub(k(128));
        let cr = cr.wrapping_sub(k(128));
        [
            base.wrapping_add(cr.wrapping_mul(k(91_881))).shr::<16>(),
            base.wrapping_sub(cb.wrapping_mul(k(22_553)))
                .wrapping_sub(cr.wrapping_mul(k(46_802)))
                .shr::<16>(),
            base.wrapping_add(cb.wrapping_mul(k(116_130))).shr::<16>(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::super::vector_pixels::map_rgb_row;
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{rgb_to_ycbcr, ycbcr_to_rgb};
    use eidos_frame::PackedChannels;

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    fn offsets(channels: PackedChannels) -> ([usize; 3], Option<usize>) {
        match channels {
            PackedChannels::Rgb => ([0, 1, 2], None),
            PackedChannels::Bgr => ([2, 1, 0], None),
            PackedChannels::Rgba => ([0, 1, 2], Some(3)),
            PackedChannels::Bgra => ([2, 1, 0], Some(3)),
        }
    }

    /// The scalar rows' rule, pixel by pixel.
    fn oracle(
        convert: fn(Rgb8) -> Rgb8,
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        width: usize,
        src: &[u8],
    ) -> Vec<u8> {
        let (src_rgb, src_alpha) = offsets(src_channels);
        let (dst_rgb, dst_alpha) = offsets(dst_channels);
        let (src_bpp, dst_bpp) = (
            src_channels.bytes_per_pixel(),
            dst_channels.bytes_per_pixel(),
        );
        let mut dst = vec![0u8; width * dst_bpp];
        for (pixel, out) in src.chunks_exact(src_bpp).zip(dst.chunks_exact_mut(dst_bpp)) {
            let converted = convert(Rgb8 {
                r: pixel[src_rgb[0]],
                g: pixel[src_rgb[1]],
                b: pixel[src_rgb[2]],
            });
            out[dst_rgb[0]] = converted.r;
            out[dst_rgb[1]] = converted.g;
            out[dst_rgb[2]] = converted.b;
            if let Some(alpha) = dst_alpha {
                out[alpha] = src_alpha.map_or(u8::MAX, |index| pixel[index]);
            }
        }
        dst
    }

    #[test]
    fn vector_ycbcr_rows_match_the_scalar_reference_for_every_layout_pair_and_tail() {
        for (forward, convert) in [
            (true, rgb_to_ycbcr as fn(Rgb8) -> Rgb8),
            (false, ycbcr_to_rgb),
        ] {
            for src_channels in LAYOUTS {
                for dst_channels in LAYOUTS {
                    for width in (0..70).chain([257, 1000]) {
                        let src: Vec<u8> = (0..width * src_channels.bytes_per_pixel())
                            .map(|index| (index * 97 + 13 + width) as u8)
                            .collect();
                        let mut dst = vec![0u8; width * dst_channels.bytes_per_pixel()];
                        let row = if forward {
                            map_rgb_row(
                                RgbToYcbcr,
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut dst,
                            )
                        } else {
                            map_rgb_row(
                                YcbcrToRgb,
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut dst,
                            )
                        };
                        row.expect("row converts");
                        assert_eq!(
                            dst,
                            oracle(convert, src_channels, dst_channels, width, &src),
                            "forward={forward} {src_channels:?}->{dst_channels:?} width={width}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn vector_ycbcr_covers_every_rgb_value() {
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::Neon32),
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::Rvv),
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::Neon64),
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::X86Sse2),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::Neon32),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::Neon64),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                // Every 24-bit color once, as RGB -> YCbCr and YCbCr -> RGB rows.
                let src: Vec<u8> = (0u32..1 << 24)
                    .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                    .collect();
                let width = 1 << 24;
                for (forward, convert) in [
                    (true, rgb_to_ycbcr as fn(Rgb8) -> Rgb8),
                    (false, ycbcr_to_rgb),
                ] {
                    let mut dst = vec![0u8; src.len()];
                    if forward {
                        map_rgb_row(
                            RgbToYcbcr,
                            PackedChannels::Rgb,
                            PackedChannels::Rgb,
                            width,
                            &src,
                            &mut dst,
                        )
                    } else {
                        map_rgb_row(
                            YcbcrToRgb,
                            PackedChannels::Rgb,
                            PackedChannels::Rgb,
                            width,
                            &src,
                            &mut dst,
                        )
                    }
                    .expect("row converts");
                    assert!(
                        dst == oracle(
                            convert,
                            PackedChannels::Rgb,
                            PackedChannels::Rgb,
                            width,
                            &src
                        ),
                        "forward={forward}"
                    );
                }
            },
        );
    }
}
