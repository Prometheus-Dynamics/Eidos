//! NV12, NV21, YUYV and UYVY rows to packed RGB on the shared vector lanes.
//!
//! A register covers `V::LANES` pixels starting on an even pixel, so its
//! chroma is `V::LANES / 2` whole pairs: their U and V bytes are split
//! apart and each one doubled across its two pixels. The arithmetic is
//! [`YuvCoefficients::rgb`]'s 20-bit fixed point lane by lane, with the
//! saturating narrow as its clamp, so every backend is byte-identical to the
//! scalar rows.

use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I32Of, I32x, Map3I32, U8Kernel, U8x, dispatch, map3_i32};

use super::{ROUND, SHIFT, YuvCoefficients};
use crate::rows::store_rgb;

// `shr::<20>` below is the scalar rows' `>> SHIFT`.
const _: () = assert!(SHIFT == 20);

/// Where a row's luma and chroma bytes are.
#[derive(Clone, Copy)]
pub(super) enum YuvRow<'a> {
    /// A luma row and its interleaved chroma row (`u_first` for NV12).
    SemiPlanar {
        luma: &'a [u8],
        chroma: &'a [u8],
        u_first: bool,
    },
    /// Two pixels in four bytes: luma on the even bytes (`luma_even`, YUYV)
    /// or the odd ones (UYVY); `u_first` when U comes before V.
    Packed {
        src: &'a [u8],
        luma_even: bool,
        u_first: bool,
    },
}

/// Converts the first pixels of a row in whole registers and returns how
/// many it wrote (even, at most `width`) and the backend, or `(0, None)`
/// when no register fits. The caller's scalar row finishes the rest.
pub(super) fn yuv_row(
    coefficients: YuvCoefficients,
    channels: PackedChannels,
    width: usize,
    row: YuvRow<'_>,
    dst: &mut [u8],
) -> (usize, Option<CvBackendKind>) {
    struct Job<'a, 'b> {
        coefficients: YuvCoefficients,
        channels: PackedChannels,
        width: usize,
        row: YuvRow<'a>,
        dst: &'b mut [u8],
    }
    impl U8Kernel for Job<'_, '_> {
        type Output = usize;
        #[inline(always)]
        fn run<V: U8x>(self) -> usize {
            if V::LANES < 2 {
                return 0;
            }
            let bpp = self.channels.bytes_per_pixel();
            // Every register needs its whole source: the scalar rows read
            // missing chroma as 128, which only they handle.
            let available = match self.row {
                YuvRow::SemiPlanar { luma, chroma, .. } => luma.len().min(chroma.len()),
                YuvRow::Packed { src, .. } => src.len() / 2,
            };
            let pixels = self.width.min(available).min(self.dst.len() / bpp);
            let full = pixels / V::LANES * V::LANES;
            let map = YuvMap(self.coefficients);
            for x in (0..full).step_by(V::LANES) {
                let (y, chroma, u_first) = match self.row {
                    YuvRow::SemiPlanar {
                        luma,
                        chroma,
                        u_first,
                    } => (V::load(&luma[x..]), V::load(&chroma[x..]), u_first),
                    YuvRow::Packed {
                        src,
                        luma_even,
                        u_first,
                    } => {
                        let [even, odd] = V::load2(&src[2 * x..]);
                        if luma_even {
                            (even, odd, u_first)
                        } else {
                            (odd, even, u_first)
                        }
                    }
                };
                let [first, second] = V::unzip(chroma, chroma);
                let (u, v) = if u_first {
                    (first, second)
                } else {
                    (second, first)
                };
                let rgb = map3_i32::<V, YuvMap>(map, [y, doubled(u), doubled(v)]);
                store_rgb(self.channels, &mut self.dst[x * bpp..], rgb, None);
            }
            full
        }
    }
    let (done, backend) = dispatch(Job {
        coefficients,
        channels,
        width,
        row,
        dst,
    });
    (done, (done > 0).then_some(backend))
}

/// Lanes `0..LANES / 2` of `half`, each one twice: `h0 h0 h1 h1 ...`.
#[inline(always)]
fn doubled<V: U8x>(half: V) -> V {
    V::zip(half, half)[0]
}

#[derive(Clone, Copy)]
struct YuvMap(YuvCoefficients);

impl Map3I32 for YuvMap {
    #[inline(always)]
    fn map<V: U8x>(self, [y, u, v]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let c = self.0;
        let k = I32Of::<V>::splat;
        let y = y
            .wrapping_sub(k(c.y_offset))
            .max(k(0))
            .wrapping_mul(k(c.cy))
            .wrapping_add(k(ROUND));
        let u = u.wrapping_sub(k(128));
        let v = v.wrapping_sub(k(128));
        [
            channel::<V>(y, v.wrapping_mul(k(c.cvr))),
            channel::<V>(
                y,
                v.wrapping_mul(k(c.cvg))
                    .wrapping_add(u.wrapping_mul(k(c.cug))),
            ),
            channel::<V>(y, u.wrapping_mul(k(c.cub))),
        ]
    }
}

/// `(y + chroma) >> 20`, `y` already rounded. A function rather than a
/// closure so it always inlines into the `target_feature` entry.
#[inline(always)]
fn channel<V: U8x>(y: I32Of<V>, chroma: I32Of<V>) -> I32Of<V> {
    y.wrapping_add(chroma).shr::<20>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{YuvMatrix, YuvRange, YuvToRgbConfig};

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    fn bytes(seed: u32, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state >> 7) as u8
            })
            .collect()
    }

    fn store(channels: PackedChannels, dst: &mut [u8], [r, g, b]: [u8; 3]) {
        let px: &[u8] = match channels {
            PackedChannels::Rgb => &[r, g, b],
            PackedChannels::Bgr => &[b, g, r],
            PackedChannels::Rgba => &[r, g, b, 255],
            PackedChannels::Bgra => &[b, g, r, 255],
        };
        dst[..px.len()].copy_from_slice(px);
    }

    /// Every (Y, U, V) byte triple through each matrix and range, as NV12,
    /// NV21, YUYV and UYVY rows into every packed layout, at widths around
    /// every register size; the vector pixels match the scalar rule and the
    /// pixels past them stay untouched.
    #[test]
    fn vector_yuv_rows_match_the_scalar_rule_for_every_value_layout_and_width() {
        crate::accel::conform_all(
            &[
                ("eidos.color.yuv_to_rgb", daedalus_accel::Backend::Neon32),
                ("eidos.color.yuv_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.yuv_to_rgb", daedalus_accel::Backend::Neon64),
                ("eidos.color.yuv_to_rgb", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.yuv_to_rgb", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                // All 2^24 triples: the chroma pair of pixels 2j, 2j + 1 runs
                // over every (U, V), and round r gives them Y = 2r and 2r + 1.
                let pixels = 1usize << 17;
                let mut luma = vec![0u8; pixels];
                let mut chroma = vec![0u8; pixels];
                for (matrix, range) in [
                    (YuvMatrix::Bt601, YuvRange::Limited),
                    (YuvMatrix::Bt601, YuvRange::Full),
                    (YuvMatrix::Bt709, YuvRange::Limited),
                    (YuvMatrix::Bt709, YuvRange::Full),
                ] {
                    let c = YuvCoefficients::new(YuvToRgbConfig { matrix, range });
                    for round in 0..128usize {
                        for x in 0..pixels {
                            luma[x] = (2 * round + x % 2) as u8;
                            let pair = x / 2;
                            chroma[x] = if x % 2 == 0 {
                                (pair >> 8) as u8
                            } else {
                                pair as u8
                            };
                        }
                        let mut dst = vec![0u8; pixels * 3];
                        let (done, _) = yuv_row(
                            c,
                            PackedChannels::Rgb,
                            pixels,
                            YuvRow::SemiPlanar {
                                luma: &luma,
                                chroma: &chroma,
                                u_first: true,
                            },
                            &mut dst,
                        );
                        // Every lane count divides 2^17.
                        assert_eq!(done, pixels);
                        for x in 0..done {
                            let pair = (x / 2) * 2;
                            let want = c.rgb(luma[x], chroma[pair], chroma[pair + 1]);
                            assert_eq!(dst[x * 3..x * 3 + 3], want, "{matrix:?} {range:?} x={x}");
                        }
                    }
                }
                let c = YuvCoefficients::new(YuvToRgbConfig {
                    matrix: YuvMatrix::Bt601,
                    range: YuvRange::Limited,
                });
                for width in (0..80).chain([255, 256, 257, 1000]) {
                    let luma = bytes(3 + width as u32, width);
                    let chroma = bytes(5 + width as u32, width.next_multiple_of(2));
                    let packed = bytes(7 + width as u32, width.next_multiple_of(2) * 2);
                    for channels in LAYOUTS {
                        let bpp = channels.bytes_per_pixel();
                        for u_first in [true, false] {
                            let mut dst = vec![0xA5u8; width * bpp + 7];
                            let (done, _) = yuv_row(
                                c,
                                channels,
                                width,
                                YuvRow::SemiPlanar {
                                    luma: &luma,
                                    chroma: &chroma,
                                    u_first,
                                },
                                &mut dst,
                            );
                            assert!(done <= width && done % 2 == 0);
                            let mut want = vec![0xA5u8; width * bpp + 7];
                            for x in 0..done {
                                let pair = (x / 2) * 2;
                                let (u, v) = if u_first {
                                    (chroma[pair], chroma[pair + 1])
                                } else {
                                    (chroma[pair + 1], chroma[pair])
                                };
                                store(channels, &mut want[x * bpp..], c.rgb(luma[x], u, v));
                            }
                            assert_eq!(dst, want, "semi-planar {channels:?} {width} {u_first}");
                        }
                        for (luma_even, u_first, [y0, u, y1, v]) in [
                            (true, true, [0usize, 1, 2, 3]),
                            (false, true, [1, 0, 3, 2]),
                            (true, false, [0, 3, 2, 1]),
                            (false, false, [1, 2, 3, 0]),
                        ] {
                            let mut dst = vec![0xA5u8; width * bpp + 7];
                            let (done, _) = yuv_row(
                                c,
                                channels,
                                width,
                                YuvRow::Packed {
                                    src: &packed,
                                    luma_even,
                                    u_first,
                                },
                                &mut dst,
                            );
                            assert!(done <= width && done % 2 == 0);
                            let mut want = vec![0xA5u8; width * bpp + 7];
                            for x in 0..done {
                                let base = (x / 2) * 4;
                                let y = packed[base + if x % 2 == 0 { y0 } else { y1 }];
                                store(
                                    channels,
                                    &mut want[x * bpp..],
                                    c.rgb(y, packed[base + u], packed[base + v]),
                                );
                            }
                            assert_eq!(
                                dst, want,
                                "packed {channels:?} {width} {luma_even} {u_first}"
                            );
                        }
                    }
                }
            },
        );
    }
}
