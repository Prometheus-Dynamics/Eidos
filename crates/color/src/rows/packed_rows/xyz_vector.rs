//! RGB <-> XYZ on the shared vector lanes.
//!
//! OpenCV's 12-bit fixed-point 3x3 matrices, `(sum + 2^11) >> 12` per row
//! lane by lane, with the saturating narrow as the scalar clamp, so every
//! backend is byte-identical to the scalar rows.

use eidos_frame::vector::{I32Of, I32x, Map3I32, U8x};

/// A 12-bit fixed-point 3x3 matrix over the three channels.
#[derive(Clone, Copy)]
pub(super) struct Xyz3x3(pub(super) &'static [[i32; 3]; 3]);

impl Map3I32 for Xyz3x3 {
    #[inline(always)]
    fn map<V: U8x>(self, abc: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let m = self.0;
        [
            row::<V>(abc, m[0]),
            row::<V>(abc, m[1]),
            row::<V>(abc, m[2]),
        ]
    }
}

/// `(a * m0 + b * m1 + c * m2 + 2^11) >> 12`. A function rather than a
/// closure so it always inlines into the `target_feature` entry.
#[inline(always)]
fn row<V: U8x>([a, b, c]: [I32Of<V>; 3], [m0, m1, m2]: [i32; 3]) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    a.wrapping_mul(k(m0))
        .wrapping_add(b.wrapping_mul(k(m1)))
        .wrapping_add(c.wrapping_mul(k(m2)))
        .wrapping_add(k(1 << 11))
        .shr::<12>()
}

#[cfg(test)]
mod tests {
    use super::super::vector_pixels::map_rgb_row;
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{RGB_TO_XYZ_FIXED, XYZ_TO_RGB_FIXED, rgb_to_xyz8, xyz8_to_rgb};
    use eidos_frame::PackedChannels;

    type Convert = fn(Rgb8) -> Rgb8;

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

    /// Every 24-bit value both ways, then every layout pair at widths around
    /// every register size (destination alpha is the source's, else 255).
    #[test]
    fn vector_xyz_rows_match_the_scalar_rule_for_every_value_and_layout() {
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::Neon32),
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::Rvv),
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::Neon64),
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::X86Sse2),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::Neon32),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::Neon64),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let maps: [(Xyz3x3, Convert); 2] = [
                    (Xyz3x3(&RGB_TO_XYZ_FIXED), rgb_to_xyz8),
                    (Xyz3x3(&XYZ_TO_RGB_FIXED), xyz8_to_rgb),
                ];
                let every: Vec<u8> = (0u32..1 << 24)
                    .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                    .collect();
                for (map, convert) in maps {
                    let mut dst = vec![0u8; every.len()];
                    map_rgb_row(
                        map,
                        PackedChannels::Rgb,
                        PackedChannels::Rgb,
                        1 << 24,
                        &every,
                        &mut dst,
                    )
                    .expect("row converts");
                    for (pixel, out) in every.chunks_exact(3).zip(dst.chunks_exact(3)) {
                        let want = convert(Rgb8 {
                            r: pixel[0],
                            g: pixel[1],
                            b: pixel[2],
                        });
                        assert_eq!(out, [want.r, want.g, want.b], "{pixel:?}");
                    }
                    for src_channels in LAYOUTS {
                        for dst_channels in LAYOUTS {
                            let (src_bpp, dst_bpp) = (
                                src_channels.bytes_per_pixel(),
                                dst_channels.bytes_per_pixel(),
                            );
                            for width in (0..70).chain([257, 1000]) {
                                let src: Vec<u8> = (0..width * src_bpp)
                                    .map(|i| (i * 97 + 13 + width) as u8)
                                    .collect();
                                let mut dst = vec![0u8; width * dst_bpp];
                                map_rgb_row(map, src_channels, dst_channels, width, &src, &mut dst)
                                    .expect("row converts");
                                let (src_rgb, src_alpha) = offsets(src_channels);
                                let (dst_rgb, dst_alpha) = offsets(dst_channels);
                                let mut want = vec![0u8; width * dst_bpp];
                                for (pixel, out) in src
                                    .chunks_exact(src_bpp)
                                    .zip(want.chunks_exact_mut(dst_bpp))
                                {
                                    let c = convert(Rgb8 {
                                        r: pixel[src_rgb[0]],
                                        g: pixel[src_rgb[1]],
                                        b: pixel[src_rgb[2]],
                                    });
                                    out[dst_rgb[0]] = c.r;
                                    out[dst_rgb[1]] = c.g;
                                    out[dst_rgb[2]] = c.b;
                                    if let Some(alpha) = dst_alpha {
                                        out[alpha] = src_alpha.map_or(u8::MAX, |i| pixel[i]);
                                    }
                                }
                                assert_eq!(dst, want, "{src_channels:?}->{dst_channels:?} {width}");
                            }
                        }
                    }
                }
            },
        );
    }
}
