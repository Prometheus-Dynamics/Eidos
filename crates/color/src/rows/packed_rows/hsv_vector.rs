//! Encoded HSV <-> RGB on the shared vector lanes.
//!
//! `RgbToHsv` recomputes the scalar tables' entries in lanes: the same `f32`
//! operations in the same order (IEEE-exact on every backend), then rounds
//! the non-negative results by adding `0.5` and truncating, which agrees
//! with the tables' `round` on every input. `HsvToRgb` is the integer direct-hue form of
//! [`encoded_hsv_to_rgb`](super::super::color_math::encoded_hsv_to_rgb).
//! Both are checked against the scalar rows for every 24-bit input.

use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, Map3I32, U8x};

#[derive(Clone, Copy)]
pub(super) struct RgbToHsv;

#[derive(Clone, Copy)]
pub(super) struct HsvToRgb;

impl Map3I32 for RgbToHsv {
    #[inline(always)]
    fn map<V: U8x>(self, [r, g, b]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let k = I32Of::<V>::splat;
        let f = F32Of::<V>::splat;
        let max = r.max(g).max(b);
        let delta = max.wrapping_sub(r.min(g).min(b));
        // Sector order and differences as the scalar branches: red, green, blue.
        let red = max.eq_mask(r);
        let green = max.eq_mask(g);
        let diff = I32x::select(
            red,
            g.wrapping_sub(b),
            I32x::select(green, b.wrapping_sub(r), r.wrapping_sub(g)),
        );
        let offset = I32x::select(red, k(0), I32x::select(green, k(2), k(4)));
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
        [hue, saturation, max]
    }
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
        let src = every_rgb();
        let width = 1 << 24;
        let tables = rgb_to_encoded_hsv_tables();
        let mut dst = vec![0u8; src.len()];
        map_rgb_row(
            RgbToHsv,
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
    }
}
