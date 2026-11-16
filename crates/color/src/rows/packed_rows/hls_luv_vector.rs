//! Encoded HLS and L*u*v* <-> RGB on the shared vector lanes: the same
//! `f32` operations as the scalar rows in the same order (IEEE-exact on
//! every backend), so the results are the scalar ones. The cube root of the
//! Luv conversion has no exact lane form and runs lane by lane; the input
//! gamma is a table of the 256 byte values, and the output gamma, rounded to
//! a byte, a table of where each byte begins (`SrgbEncodeBytes`).

use super::super::color_math::{
    LUV_RGB_TO_XYZ, LUV_XYZ_TO_RGB, LuvLaneTables, SRGB_ENCODE_BUCKETS, SRGB_ENCODE_FIRST_BUCKET,
    SRGB_ENCODE_LINEAR_LIMIT, SrgbEncodeBytes, luv_lane_tables, srgb_encode_bytes,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, Map3I32, U8x};

#[derive(Clone, Copy)]
pub(super) struct RgbToHls;
#[derive(Clone, Copy)]
pub(super) struct HlsToRgb;
#[derive(Clone, Copy)]
pub(super) struct RgbToLuv(&'static LuvLaneTables);
#[derive(Clone, Copy)]
pub(super) struct LuvToRgb(&'static LuvLaneTables, &'static SrgbEncodeBytes);

impl RgbToLuv {
    pub(super) fn new() -> Self {
        Self(luv_lane_tables())
    }
}

impl LuvToRgb {
    pub(super) fn new() -> Self {
        Self(luv_lane_tables(), srgb_encode_bytes())
    }
}

/// `srgb_encode(linear) * 255` rounded to a byte, for `linear` in
/// `[0, 1]`: the linear part as the scalar code computes it, the power part
/// from [`SrgbEncodeBytes`] (the same bytes, without a `powf` per lane).
#[inline(always)]
fn srgb_encode_byte_lanes<V: U8x>(linear: F32Of<V>, table: &SrgbEncodeBytes) -> I32Of<V> {
    let f = F32Of::<V>::splat;
    let k = I32Of::<V>::splat;
    let low = round_even_byte::<V>(linear.mul(f(12.92)).mul(f(255.0)));
    let bits = linear.to_bits();
    let index = bits
        .shr::<15>()
        .wrapping_sub(k(SRGB_ENCODE_FIRST_BUCKET))
        .max(k(0))
        .min(k(SRGB_ENCODE_BUCKETS as i32 - 1));
    let base = I32Of::<V>::gather_u8(&table.base, index);
    let step = I32Of::<V>::gather_u32(&table.step, index);
    // Masks are -1 where set: one more where `bits >= step`.
    let high = base.wrapping_sub(bits.gt_mask(step.wrapping_sub(k(1))));
    I32Of::<V>::select(linear.gt_mask(f(SRGB_ENCODE_LINEAR_LIMIT)), high, low)
}

/// `value.round_ties_even().clamp(0.0, 255.0)` as an integer. Clamping
/// first gives the same integer and keeps truncation exact.
#[inline(always)]
fn round_even_byte<V: U8x>(value: F32Of<V>) -> I32Of<V> {
    let f = F32Of::<V>::splat;
    let k = I32Of::<V>::splat;
    let value = value.max(f(0.0)).min(f(255.0));
    let whole = value.to_i32_trunc();
    let fraction = value.sub(whole.to_f32());
    let tie_odd = fraction.eq_mask(f(0.5)).and(whole.and(k(1)).eq_mask(k(1)));
    // Masks are -1 where set.
    whole.wrapping_sub(fraction.gt_mask(f(0.5)).or(tie_odd))
}

impl Map3I32 for RgbToHls {
    #[inline(always)]
    fn map<V: U8x>(self, [r, g, b]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let f = F32Of::<V>::splat;
        let unit = f(1.0 / 255.0);
        let (r, g, b) = (
            r.to_f32().mul(unit),
            g.to_f32().mul(unit),
            b.to_f32().mul(unit),
        );
        let vmax = r.max(g).max(b);
        let vmin = r.min(g).min(b);
        let diff = vmax.sub(vmin);
        let l = vmax.add(vmin).mul(f(0.5));
        let s = F32Of::<V>::select(
            f(0.5).gt_mask(l),
            diff.div(vmax.add(vmin)),
            diff.div(f(2.0).sub(vmax).sub(vmin)),
        );
        let scale = f(60.0).div(diff);
        let h = F32Of::<V>::select(
            vmax.eq_mask(r),
            g.sub(b).mul(scale),
            F32Of::<V>::select(
                vmax.eq_mask(g),
                b.sub(r).mul(scale).add(f(120.0)),
                r.sub(g).mul(scale).add(f(240.0)),
            ),
        );
        let h = F32Of::<V>::select(f(0.0).gt_mask(h), h.add(f(360.0)), h);
        let chromatic = diff.gt_mask(f(f32::EPSILON));
        let h = F32Of::<V>::select(chromatic, h, f(0.0));
        let s = F32Of::<V>::select(chromatic, s, f(0.0));
        [
            round_even_byte::<V>(h.mul(f(0.5))),
            round_even_byte::<V>(l.mul(f(255.0))),
            round_even_byte::<V>(s.mul(f(255.0))),
        ]
    }
}

/// Which of p2, p1, rising, falling each of B, G, R takes per sector.
const HLS_SECTORS: [[usize; 3]; 6] = [
    [1, 3, 0],
    [1, 0, 2],
    [3, 0, 1],
    [0, 2, 1],
    [0, 1, 3],
    [2, 1, 0],
];

#[inline(always)]
fn sector_value<V: U8x>(sector: I32Of<V>, tab: [F32Of<V>; 4], channel: usize) -> F32Of<V> {
    let mut value = tab[HLS_SECTORS[5][channel]];
    let mut k = 0;
    while k < 5 {
        value = F32Of::<V>::select(
            sector.eq_mask(I32Of::<V>::splat(k as i32)),
            tab[HLS_SECTORS[k][channel]],
            value,
        );
        k += 1;
    }
    value
}

impl Map3I32 for HlsToRgb {
    #[inline(always)]
    fn map<V: U8x>(self, [h, l, s]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let f = F32Of::<V>::splat;
        let unit = f(1.0 / 255.0);
        let l = l.to_f32().mul(unit);
        let s = s.to_f32().mul(unit);
        let p2 = F32Of::<V>::select(
            f(0.5).ge_mask(l),
            l.mul(f(1.0).add(s)),
            l.add(s).sub(l.mul(s)),
        );
        let p1 = f(2.0).mul(l).sub(p2);
        // A byte hue reaches 8.5 at most, so one wrap is the scalar's loop.
        let h = h.to_f32().mul(f(6.0 / 180.0));
        let h = F32Of::<V>::select(h.ge_mask(f(6.0)), h.sub(f(6.0)), h);
        let sector = h.to_i32_trunc();
        let h = h.sub(sector.to_f32());
        let span = p2.sub(p1);
        let tab = [p2, p1, p1.add(span.mul(f(1.0).sub(h))), p1.add(span.mul(h))];
        let grey = s.eq_mask(f(0.0));
        let b = F32Of::<V>::select(grey, l, sector_value::<V>(sector, tab, 0));
        let g = F32Of::<V>::select(grey, l, sector_value::<V>(sector, tab, 1));
        let r = F32Of::<V>::select(grey, l, sector_value::<V>(sector, tab, 2));
        [
            round_even_byte::<V>(r.mul(f(255.0))),
            round_even_byte::<V>(g.mul(f(255.0))),
            round_even_byte::<V>(b.mul(f(255.0))),
        ]
    }
}

/// `f` applied lane by lane.
#[inline(always)]
fn each_lane<V: U8x>(value: F32Of<V>, f: fn(f32) -> f32) -> F32Of<V> {
    let mut lanes = [0.0f32; 8];
    value.store(&mut lanes);
    for lane in &mut lanes[..F32Of::<V>::LANES] {
        *lane = f(*lane);
    }
    F32Of::<V>::load(&lanes)
}

/// `row[0] * v[0] + row[1] * v[1] + row[2] * v[2]`.
#[inline(always)]
fn dot<V: U8x>(row: &[f32; 3], v: [F32Of<V>; 3]) -> F32Of<V> {
    let f = F32Of::<V>::splat;
    f(row[0])
        .mul(v[0])
        .add(f(row[1]).mul(v[1]))
        .add(f(row[2]).mul(v[2]))
}

impl Map3I32 for RgbToLuv {
    #[inline(always)]
    fn map<V: U8x>(self, [r, g, b]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let f = F32Of::<V>::splat;
        let tables = self.0;
        let linear = [
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, r)),
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, g)),
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, b)),
        ];
        let x = dot::<V>(&LUV_RGB_TO_XYZ[0], linear);
        let y = dot::<V>(&LUV_RGB_TO_XYZ[1], linear);
        let z = dot::<V>(&LUV_RGB_TO_XYZ[2], linear);
        let fy = F32Of::<V>::select(
            y.gt_mask(f(0.008_856)),
            each_lane::<V>(y, |v| v.cbrt()),
            f(7.787).mul(y).add(f(16.0 / 116.0)),
        );
        let l = f(116.0).mul(fy).sub(f(16.0));
        let d = f(4.0 * 13.0).div(
            x.add(f(15.0).mul(y))
                .add(f(3.0).mul(z))
                .max(f(f32::EPSILON)),
        );
        let u = l.mul(x.mul(d).sub(f(13.0 * tables.un)));
        let v = l.mul(f(9.0 * 0.25).mul(y).mul(d).sub(f(13.0 * tables.vn)));
        [
            round_even_byte::<V>(l.mul(f(2.55))),
            round_even_byte::<V>(u.mul(f(0.720_339)).add(f(96.525_42))),
            round_even_byte::<V>(v.mul(f(0.973_282_44)).add(f(136.259_54))),
        ]
    }
}

impl Map3I32 for LuvToRgb {
    #[inline(always)]
    fn map<V: U8x>(self, [l, u, v]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let f = F32Of::<V>::splat;
        let tables = self.0;
        let l = l.to_f32().mul(f(100.0 / 255.0));
        let u = u.to_f32().mul(f(1.388_235_3)).sub(f(134.0));
        let v = v.to_f32().mul(f(1.027_451)).sub(f(140.0));
        let t = l.add(f(16.0)).mul(f(1.0 / 116.0));
        let y = F32Of::<V>::select(l.ge_mask(f(8.0)), t.mul(t).mul(t), l.mul(f(1.0 / 903.3)));
        let l13 = l.mul(f(13.0));
        let up = f(3.0).mul(u.add(l13.mul(f(tables.un))));
        let vp = f(0.25)
            .div(v.add(l13.mul(f(tables.vn))))
            .max(f(-0.25))
            .min(f(0.25));
        let x = f(3.0).mul(up).mul(vp).mul(y).max(f(0.0)).min(f(2.0));
        let z = y
            .mul(f(12.0 * 13.0).mul(l).sub(up).mul(vp).sub(f(5.0)))
            .max(f(0.0))
            .min(f(2.0));
        let xyz = [x, y, z];
        let mut out = [I32Of::<V>::splat(0); 3];
        let mut channel = 0;
        while channel < 3 {
            let linear = dot::<V>(&LUV_XYZ_TO_RGB[channel], xyz)
                .max(f(0.0))
                .min(f(1.0));
            out[channel] = srgb_encode_byte_lanes::<V>(linear, self.1);
            channel += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::vector_pixels::map_rgb_row;
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{
        encoded_hls_to_rgb, encoded_luv_to_rgb, rgb_to_encoded_hls, rgb_to_encoded_luv,
    };
    use daedalus_accel::Backend::{Neon64, X86Avx2};
    use eidos_frame::PackedChannels;
    use eidos_frame::vector::Map3I32;
    use std::vec::Vec;

    const OPS: [&str; 4] = [
        "eidos.color.rgb_to_hls",
        "eidos.color.hls_to_rgb",
        "eidos.color.rgb_to_luv",
        "eidos.color.luv_to_rgb",
    ];

    fn conform(run: impl Fn()) {
        let mut claims = Vec::new();
        for op in OPS {
            claims.push((op, Neon64));
            claims.push((op, X86Avx2));
        }
        crate::accel::conform_all(&claims, run);
    }

    fn scalar_pixel(kind: usize, p: Rgb8) -> Rgb8 {
        match kind {
            0 => rgb_to_encoded_hls(p),
            1 => encoded_hls_to_rgb(p.r, p.g, p.b),
            2 => rgb_to_encoded_luv(p),
            _ => encoded_luv_to_rgb(p.r, p.g, p.b),
        }
    }

    fn lane_row(
        kind: usize,
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) {
        fn run<M: Map3I32>(
            map: M,
            s: PackedChannels,
            d: PackedChannels,
            width: usize,
            src: &[u8],
            dst: &mut [u8],
        ) {
            map_rgb_row(map, s, d, width, src, dst).expect("row converts");
        }
        match kind {
            0 => run(RgbToHls, src_channels, dst_channels, width, src, dst),
            1 => run(HlsToRgb, src_channels, dst_channels, width, src, dst),
            2 => run(RgbToLuv::new(), src_channels, dst_channels, width, src, dst),
            _ => run(LuvToRgb::new(), src_channels, dst_channels, width, src, dst),
        }
    }

    #[test]
    fn hls_luv_lanes_match_the_scalar_rows_for_every_layout_pair_and_tail() {
        conform(|| {
            let layouts = [
                PackedChannels::Rgb,
                PackedChannels::Bgr,
                PackedChannels::Rgba,
                PackedChannels::Bgra,
            ];
            for kind in 0..4 {
                for src_channels in layouts {
                    for dst_channels in layouts {
                        for width in (0..70).chain([95, 127, 129, 257]) {
                            let src: Vec<u8> = (0..width * src_channels.bytes_per_pixel())
                                .map(|i| match i % 11 {
                                    0 => 0,
                                    1 => 255,
                                    _ => (i * 97 + width) as u8,
                                })
                                .collect();
                            let len = width * dst_channels.bytes_per_pixel();
                            let (mut actual, mut expected) = (vec![7u8; len], vec![7u8; len]);
                            lane_row(kind, src_channels, dst_channels, width, &src, &mut actual);
                            super::super::transform_packed_rgb_row(
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut expected,
                                |p| scalar_pixel(kind, p),
                            );
                            assert_eq!(actual, expected, "kind {kind} width {width}");
                        }
                    }
                }
            }
        });
    }

    fn check_grid(kind: usize, step: usize) {
        let mut src = Vec::new();
        for a in (0..=255usize).step_by(step).chain([255]) {
            for b in (0..=255usize).step_by(step).chain([255]) {
                for c in (0..=255usize).step_by(step).chain([255]) {
                    src.extend_from_slice(&[a as u8, b as u8, c as u8]);
                }
            }
        }
        let width = src.len() / 3;
        let mut dst = vec![0u8; src.len()];
        lane_row(
            kind,
            PackedChannels::Rgb,
            PackedChannels::Rgb,
            width,
            &src,
            &mut dst,
        );
        for (pixel, out) in src.chunks_exact(3).zip(dst.chunks_exact(3)) {
            let p = scalar_pixel(
                kind,
                Rgb8 {
                    r: pixel[0],
                    g: pixel[1],
                    b: pixel[2],
                },
            );
            assert_eq!(out, [p.r, p.g, p.b], "kind {kind} input {pixel:?}");
        }
    }

    #[test]
    fn hls_lanes_cover_every_24_bit_value() {
        conform(|| {
            check_grid(0, 1);
            check_grid(1, 1);
        });
    }

    #[test]
    fn luv_lanes_match_the_scalar_rows_on_a_dense_grid() {
        conform(|| {
            check_grid(2, 3);
            check_grid(3, 3);
        });
    }
}
