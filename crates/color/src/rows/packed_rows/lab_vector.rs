//! Encoded Lab <-> RGB on the shared vector lanes.
//!
//! Both kernels recompute the scalar tables' entries in lanes and keep
//! only the lookups that have no exact arithmetic form, as gathers.
//! `RgbToLab` gathers each channel's linear value, forms the unit-index
//! contributions of
//! [`rgb_to_encoded_lab_fixed_with_tables`](super::super::color_math::rgb_to_encoded_lab_fixed_with_tables)
//! with one rounded product each ([`LabLaneTables::scale`]), gathers the
//! cube roots and computes the encodings, affine in those, in integer
//! lanes. `LabToRgb` recomputes the entries of the 65,536-entry `(l, a)`
//! and `(l, b)` tables with the same `f32` operations in the same order
//! (IEEE-exact on every backend) and gathers only the sRGB encoding, byte
//! by byte: on AVX2 that beat the 16-bit hardware gather.
//!
//! Where the lanes round differently from the scalar tables (adding `0.5`
//! before truncating, no `u16` bias round trip) the results still agree:
//! both kernels are checked against the scalar rows for every 24-bit input.

use super::super::color_math::{
    LabLaneTables, lab_constants::*, lab_lane_tables, linear_to_srgb_unit_table,
};
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, Map3I32, U8x};

#[derive(Clone, Copy)]
pub(super) struct RgbToLab(&'static LabLaneTables);

#[derive(Clone, Copy)]
pub(super) struct LabToRgb(&'static [u8; 8_192]);

impl RgbToLab {
    pub(super) fn new() -> Self {
        Self(lab_lane_tables())
    }
}

impl LabToRgb {
    pub(super) fn new() -> Self {
        Self(linear_to_srgb_unit_table())
    }
}

impl Map3I32 for RgbToLab {
    #[inline(always)]
    fn map<V: U8x>(self, [r, g, b]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let tables = self.0;
        let k = I32Of::<V>::splat;
        let linear = [
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, r)),
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, g)),
            F32Of::<V>::from_bits(I32Of::<V>::gather_u32(&tables.linear, b)),
        ];
        let fx = cube_root::<V>(tables, unit_index_sum::<V>(linear, tables.scale[0]));
        let fy = cube_root::<V>(tables, unit_index_sum::<V>(linear, tables.scale[1]));
        let fz = cube_root::<V>(tables, unit_index_sum::<V>(linear, tables.scale[2]));
        // L = round(255 * (116 fy - 16 * 2^15) / (100 * 2^15)), whose
        // numerator is positive: floor((29_580 fy - 132_055_040) / 2^15 / 100),
        // the division by 100 as `(m * 5_243) >> 19`, exact for m <= 29_580.
        let l = fy
            .wrapping_mul(k(29_580))
            .wrapping_sub(k(132_055_040))
            .shr::<15>()
            .wrapping_mul(k(5_243))
            .shr::<19>();
        // a and b round `500 d / 2^15 + 128` and `200 d / 2^15 + 128` half
        // away from zero and clamp; negative values clamp to 0 either way.
        let a = encode_difference::<V, 500>(fx.wrapping_sub(fy));
        let b = encode_difference::<V, 200>(fy.wrapping_sub(fz));
        [l, a, b]
    }
}

/// The sum of the three channels' rounded unit-index contributions
/// (all non-negative, so rounding is truncation after adding `0.5`).
#[inline(always)]
fn unit_index_sum<V: U8x>(linear: [F32Of<V>; 3], scale: [f32; 3]) -> I32Of<V> {
    let half = F32Of::<V>::splat(0.5);
    let mut sum = I32Of::<V>::splat(0);
    for (linear, scale) in linear.into_iter().zip(scale) {
        let contribution = linear.mul(F32Of::<V>::splat(scale)).add(half);
        sum = sum.wrapping_add(contribution.to_i32_trunc());
    }
    sum
}

/// The cube-root table entry at the non-negative unit index `index`,
/// clamped into range.
#[inline(always)]
fn cube_root<V: U8x>(tables: &LabLaneTables, index: I32Of<V>) -> I32Of<V> {
    let index = index.min(I32Of::<V>::splat(UNIT_LOOKUP_MAX));
    I32Of::<V>::gather_u32(&tables.lab_f[..], index)
}

/// `(SCALE * diff + 128 * 2^15 + 2^14) >> 15`, which `map3_i32` clamps to
/// `0..=255` as it narrows.
#[inline(always)]
fn encode_difference<V: U8x, const SCALE: i32>(diff: I32Of<V>) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    diff.wrapping_mul(k(SCALE))
        .wrapping_add(k(128 * 32_768 + 16_384))
        .shr::<15>()
}

impl Map3I32 for LabToRgb {
    #[inline(always)]
    fn map<V: U8x>(self, [l, a, b]: [I32Of<V>; 3]) -> [I32Of<V>; 3] {
        let f = F32Of::<V>::splat;
        let k = I32Of::<V>::splat;
        let fy = l
            .to_f32()
            .mul(f(100.0))
            .div(f(255.0))
            .add(f(16.0))
            .div(f(116.0));
        let y = lab_f_inv::<V>(fy);
        let x = f(0.950_47).mul(lab_f_inv::<V>(
            fy.add(a.wrapping_sub(k(128)).to_f32().div(f(500.0))),
        ));
        let z = f(1.088_83).mul(lab_f_inv::<V>(
            fy.sub(b.wrapping_sub(k(128)).to_f32().div(f(200.0))),
        ));
        let xy_r = f(3.240_454_2).mul(x).sub(f(1.537_138_5).mul(y));
        let xy_g = f(-0.969_266).mul(x).add(f(1.876_010_8).mul(y));
        let xy_b = f(0.055_643_4).mul(x).sub(f(0.204_025_9).mul(y));
        let srgb = &self.0[..];
        [
            srgb_channel::<V>(srgb, xy_r, f(-0.498_531_4).mul(z)),
            srgb_channel::<V>(srgb, xy_g, f(0.041_556).mul(z)),
            srgb_channel::<V>(srgb, xy_b, f(1.057_225_2).mul(z)),
        ]
    }
}

/// `lab_f_inv`: `v^3` above the linear segment, else `(v - 16/116) / 7.787`.
#[inline(always)]
fn lab_f_inv<V: U8x>(value: F32Of<V>) -> F32Of<V> {
    let f = F32Of::<V>::splat;
    let cube = value.mul(value).mul(value);
    let linear = value.sub(f(16.0 / 116.0)).div(f(7.787));
    F32x::select(cube.gt_mask(f(0.008_856)), cube, linear)
}

/// One sRGB channel from its `(l, a)` and `(l, b)` linear terms, each
/// rounded to a unit index, summed, clamped and encoded.
#[inline(always)]
fn srgb_channel<V: U8x>(srgb: &[u8], xy: F32Of<V>, z: F32Of<V>) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    let sum = unit_index::<V>(xy).wrapping_add(unit_index::<V>(z));
    I32Of::<V>::gather_u8(srgb, sum.max(k(0)).min(k(UNIT_LOOKUP_MAX)))
}

/// `round(value * 8191)`, as truncation after adding `0.5` with the sign
/// of the product.
#[inline(always)]
fn unit_index<V: U8x>(value: F32Of<V>) -> I32Of<V> {
    let scaled = value.mul(F32Of::<V>::splat(UNIT_LOOKUP_MAX_INDEX));
    let half = scaled
        .to_bits()
        .and(I32Of::<V>::splat(i32::MIN))
        .or(F32Of::<V>::splat(0.5).to_bits());
    scaled.add(F32Of::<V>::from_bits(half)).to_i32_trunc()
}

#[cfg(test)]
mod tests {
    use super::super::vector_pixels::map_rgb_row;
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{
        encoded_lab_tables, encoded_lab_to_rgb8_with_tables, linear_to_srgb_unit_table,
        rgb_to_encoded_lab_fixed_tables, rgb_to_encoded_lab_fixed_with_tables,
    };
    use eidos_frame::PackedChannels;

    fn every_rgb() -> Vec<u8> {
        (0u32..1 << 24)
            .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
            .collect()
    }

    #[test]
    fn vector_lab_rows_match_the_scalar_rows_for_every_layout_pair() {
        let layouts = [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ];
        let (lab_f, xyz, encode) = rgb_to_encoded_lab_fixed_tables();
        let (tables, srgb) = (encoded_lab_tables(), linear_to_srgb_unit_table());
        for src_channels in layouts {
            for dst_channels in layouts {
                for width in (0..70).chain([257, 1000]) {
                    let src: Vec<u8> = (0..width * src_channels.bytes_per_pixel())
                        .map(|i| match i % 11 {
                            0 => 0,
                            1 => 255,
                            _ => (i * 97 + width) as u8,
                        })
                        .collect();
                    let len = width * dst_channels.bytes_per_pixel();
                    for to_lab in [true, false] {
                        let (mut actual, mut expected) = (vec![7u8; len], vec![7u8; len]);
                        if to_lab {
                            map_rgb_row(
                                RgbToLab::new(),
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut actual,
                            )
                            .expect("row converts");
                            super::super::transform_packed_rgb_row(
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut expected,
                                |rgb| rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode),
                            );
                        } else {
                            map_rgb_row(
                                LabToRgb::new(),
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut actual,
                            )
                            .expect("row converts");
                            super::super::transform_packed_rgb_row(
                                src_channels,
                                dst_channels,
                                width,
                                &src,
                                &mut expected,
                                |rgb| {
                                    encoded_lab_to_rgb8_with_tables(
                                        rgb.r, rgb.g, rgb.b, tables, srgb,
                                    )
                                },
                            );
                        }
                        assert_eq!(
                            actual, expected,
                            "{src_channels:?} -> {dst_channels:?} width {width} to_lab {to_lab}"
                        );
                    }
                }
            }
        }
    }

    /// The lanes on RVV, where [`super::super::lab_lanes`] takes them.
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    #[test]
    fn rvv_lab_rows_match_the_scalar_rows() {
        crate::accel::conform_all(
            &[
                ("eidos.color.lab_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.rgb_to_lab", daedalus_accel::Backend::Rvv),
            ],
            || {
                if super::super::vector_pixels::lane_backend() != eidos_core::CvBackendKind::Rvv {
                    return;
                }
                assert!(super::super::lab_lanes());
                vector_lab_rows_match_the_scalar_rows_for_every_layout_pair();
            },
        );
    }

    #[test]
    fn vector_lab_covers_every_24_bit_value() {
        crate::accel::conform_all(
            &[
                ("eidos.color.lab_to_rgb", daedalus_accel::Backend::Neon64),
                ("eidos.color.rgb_to_lab", daedalus_accel::Backend::Neon64),
                ("eidos.color.lab_to_rgb", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.lab_to_rgb", daedalus_accel::Backend::X86Sse2),
                ("eidos.color.rgb_to_lab", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.rgb_to_lab", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let src = every_rgb();
                let width = 1 << 24;
                let mut dst = vec![0u8; src.len()];
                map_rgb_row(
                    RgbToLab::new(),
                    PackedChannels::Rgb,
                    PackedChannels::Rgb,
                    width,
                    &src,
                    &mut dst,
                )
                .expect("row converts");
                let (lab_f, xyz, encode) = rgb_to_encoded_lab_fixed_tables();
                for (pixel, out) in src.chunks_exact(3).zip(dst.chunks_exact(3)) {
                    let rgb = Rgb8 {
                        r: pixel[0],
                        g: pixel[1],
                        b: pixel[2],
                    };
                    let expected = rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode);
                    assert_eq!(out, [expected.r, expected.g, expected.b], "rgb {pixel:?}");
                }
                map_rgb_row(
                    LabToRgb::new(),
                    PackedChannels::Rgb,
                    PackedChannels::Rgb,
                    width,
                    &src,
                    &mut dst,
                )
                .expect("row converts");
                let (tables, srgb) = (encoded_lab_tables(), linear_to_srgb_unit_table());
                for (pixel, out) in src.chunks_exact(3).zip(dst.chunks_exact(3)) {
                    let expected =
                        encoded_lab_to_rgb8_with_tables(pixel[0], pixel[1], pixel[2], tables, srgb);
                    assert_eq!(out, [expected.r, expected.g, expected.b], "lab {pixel:?}");
                }
            },
        );
    }
}
