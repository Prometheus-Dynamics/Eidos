//! Encoded HSV <-> RGB on the shared vector lanes.
//!
//! [`rgb_to_hsv_row`] recomputes the scalar tables' entries in lanes: the
//! byte work (value, chroma, sector) on whole byte registers, then the same
//! `f32` operations as the tables in the same order (IEEE-exact on every
//! backend), rounding the non-negative results by adding `0.5` and
//! truncating, which agrees with the tables' `round` on every input.
//! `HsvToRgb` is the integer direct-hue form of
//! [`encoded_hsv_to_rgb`](super::super::color_math::encoded_hsv_to_rgb).
//! Both are checked against the scalar rows for every 24-bit input.

use super::vector_pixels::{PixelBlocks, load_rgb, run_pixel_blocks, store_rgb};
use eidos_core::{CvBackendKind, EidosError, EidosResult};
use eidos_frame::PackedChannels;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Map3I32, U8x};

#[derive(Clone, Copy)]
pub(super) struct HsvToRgb;

/// Converts one row of `width` pixels from RGB to encoded HSV on the best
/// available backend and returns the backend that ran.
pub(super) fn rgb_to_hsv_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    if src.len() < width * src_channels.bytes_per_pixel()
        || dst.len() < width * dst_channels.bytes_per_pixel()
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color row is shorter than its width",
        });
    }
    Ok(run_pixel_blocks(
        RgbToHsvRow {
            src_channels,
            dst_channels,
            src,
            dst,
        },
        width,
    ))
}

struct RgbToHsvRow<'a> {
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl PixelBlocks for RgbToHsvRow<'_> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, pixel: usize) {
        let ([r, g, b], alpha) = load_rgb::<V>(
            self.src_channels,
            &self.src[pixel * self.src_channels.bytes_per_pixel()..],
        );
        let max = r.max(g).max(b);
        let delta = max.saturating_sub(r.min(g).min(b));
        // Sector order and differences as the scalar branches: red
        // `g - b`, green `b - r`, blue `r - g`, with hue offsets 0, 2, 4.
        let (red, green) = (max.eq_mask(r), max.eq_mask(g));
        let plus = V::select(red, g, V::select(green, b, r));
        let minus = V::select(red, b, V::select(green, r, g));
        let offset = V::select(red, V::splat(0), V::select(green, V::splat(2), V::splat(4)));
        let (plus, minus) = (plus.widen(), minus.widen());
        let (delta16, max16, offset) = (delta.widen(), max.widen(), offset.widen());
        let mut hue = [V::I16::splat(0); 2];
        let mut saturation = [V::I16::splat(0); 2];
        for half in 0..2 {
            let diff = plus[half].wrapping_sub(minus[half]).widen();
            let (delta, max, offset) = (
                delta16[half].widen(),
                max16[half].widen(),
                offset[half].widen(),
            );
            let low = hsv_quarter::<V>(diff[0], delta[0], max[0], offset[0]);
            let high = hsv_quarter::<V>(diff[1], delta[1], max[1], offset[1]);
            hue[half] = I16x::narrow_sat([low[0], high[0]]);
            saturation[half] = I16x::narrow_sat([low[1], high[1]]);
        }
        store_rgb(
            self.dst_channels,
            &mut self.dst[pixel * self.dst_channels.bytes_per_pixel()..],
            [V::narrow_sat(hue), V::narrow_sat(saturation), max],
            alpha,
        );
    }
}

/// Hue and saturation table entries for one quarter register.
#[inline(always)]
fn hsv_quarter<V: U8x>(
    diff: I32Of<V>,
    delta: I32Of<V>,
    max: I32Of<V>,
    offset: I32Of<V>,
) -> [I32Of<V>; 2] {
    let k = I32Of::<V>::splat;
    let f = F32Of::<V>::splat;
    // Table entry: round(((60 * (diff / delta + offset).rem_euclid(6)) / 360) * 255).
    let ratio = diff
        .to_f32()
        .div(delta.max(k(1)).to_f32())
        .add(offset.to_f32());
    let ratio = F32x::select(f(0.0).gt_mask(ratio), ratio.add(f(6.0)), ratio);
    let hue = ratio
        .mul(f(60.0))
        .div(f(360.0))
        .mul(f(255.0))
        .add(f(0.5))
        .to_i32_trunc();
    let hue = I32x::select(delta.eq_mask(k(0)), k(0), hue);
    // round((delta / max) * 255); a zero max has a zero delta.
    let saturation = delta
        .to_f32()
        .div(max.max(k(1)).to_f32())
        .mul(f(255.0))
        .add(f(0.5))
        .to_i32_trunc();
    [hue, saturation]
}

impl Map3I32 for HsvToRgb {
    #[inline(always)]
    fn map<V: U8x>(self, [h, s, v]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let k = I32Of::<V>::splat;
        let scaled = h.wrapping_mul(k(6));
        let unwrapped = div255::<V>(scaled);
        let offset = scaled.wrapping_sub(unwrapped.wrapping_mul(k(255)));
        let odd = unwrapped.and(k(1)).eq_mask(k(1));
        let x_factor = I32x::select(odd, k(255).wrapping_sub(offset), offset);
        let sector = I32x::select(unwrapped.eq_mask(k(6)), k(0), unwrapped);

        let chroma_product = v.wrapping_mul(s);
        let m = v.wrapping_sub(div255::<V>(chroma_product.wrapping_add(k(127))));
        // `(chroma_product * (255 - x_factor) + 32_512) / 65_025`: the
        // numerator is below 2^24, so it and the correctly rounded quotient
        // are exact enough in `f32` for truncation to floor it.
        let reduction = chroma_product
            .wrapping_mul(k(255).wrapping_sub(x_factor))
            .wrapping_add(k(32_512))
            .to_f32()
            .div(F32Of::<V>::splat(65_025.0))
            .to_i32_trunc();
        let x = v.wrapping_sub(reduction);

        let (s0, s1, s2) = (
            sector.eq_mask(k(0)),
            sector.eq_mask(k(1)),
            sector.eq_mask(k(2)),
        );
        let (s3, s4, s5) = (
            sector.eq_mask(k(3)),
            sector.eq_mask(k(4)),
            sector.eq_mask(k(5)),
        );
        [
            pick::<V>(v, x, m, s0.or(s5), s1.or(s4)),
            pick::<V>(v, x, m, s1.or(s2), s0.or(s3)),
            pick::<V>(v, x, m, s3.or(s4), s2.or(s5)),
        ]
    }
}

// Kernel helpers are functions, not closures: a closure is a separate
// function that may not inline into the `target_feature` entry, and
// intrinsics outside it compile to calls.

/// `x / 255` as `(x * 32_897) >> 23`, exact for `0 <= x <= 65_152`.
#[inline(always)]
fn div255<V: U8x>(x: I32Of<V>) -> I32Of<V> {
    x.wrapping_mul(I32Of::<V>::splat(32_897)).shr::<23>()
}

/// `v` where `take_v`, else `x` where `take_x`, else `m`.
#[inline(always)]
fn pick<V: U8x>(
    v: I32Of<V>,
    x: I32Of<V>,
    m: I32Of<V>,
    take_v: I32Of<V>,
    take_x: I32Of<V>,
) -> I32Of<V> {
    I32x::select(take_v, v, I32x::select(take_x, x, m))
}

#[cfg(test)]
mod tests {
    use super::super::vector_pixels::map_rgb_row;
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{
        encoded_hsv_to_rgb, rgb_to_encoded_hsv_tables, rgb_to_encoded_hsv_with_tables,
    };
    use eidos_frame::PackedChannels;

    fn every_rgb() -> Vec<u8> {
        (0u32..1 << 24)
            .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
            .collect()
    }

    #[test]
    fn vector_hsv_covers_every_24_bit_value() {
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_hsv", daedalus_accel::Backend::Neon32),
                ("eidos.color.rgb_to_hsv", daedalus_accel::Backend::Rvv),
                ("eidos.color.rgb_to_hsv", daedalus_accel::Backend::Neon64),
                ("eidos.color.rgb_to_hsv", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.rgb_to_hsv", daedalus_accel::Backend::X86Sse2),
                ("eidos.color.hsv_to_rgb", daedalus_accel::Backend::Neon32),
                ("eidos.color.hsv_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.hsv_to_rgb", daedalus_accel::Backend::Neon64),
                ("eidos.color.hsv_to_rgb", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.hsv_to_rgb", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let src = every_rgb();
                let width = 1 << 24;
                let tables = rgb_to_encoded_hsv_tables();
                let mut dst = vec![0u8; src.len()];
                rgb_to_hsv_row(
                    PackedChannels::Rgb,
                    PackedChannels::Rgb,
                    width,
                    &src,
                    &mut dst,
                )
                .expect("row converts");
                for (pixel, out) in src.chunks_exact(3).zip(dst.chunks_exact(3)) {
                    let expected = rgb_to_encoded_hsv_with_tables(
                        Rgb8 {
                            r: pixel[0],
                            g: pixel[1],
                            b: pixel[2],
                        },
                        tables,
                    );
                    assert_eq!(out, [expected.r, expected.g, expected.b], "rgb {pixel:?}");
                }
                map_rgb_row(
                    HsvToRgb,
                    PackedChannels::Rgb,
                    PackedChannels::Rgb,
                    width,
                    &src,
                    &mut dst,
                )
                .expect("row converts");
                for (pixel, out) in src.chunks_exact(3).zip(dst.chunks_exact(3)) {
                    let expected = encoded_hsv_to_rgb(pixel[0], pixel[1], pixel[2]);
                    assert_eq!(out, [expected.r, expected.g, expected.b], "hsv {pixel:?}");
                }
            },
        );
    }
}
