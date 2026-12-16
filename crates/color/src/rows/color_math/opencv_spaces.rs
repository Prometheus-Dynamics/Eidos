//! HLS, CIE XYZ and CIE L*u*v* in OpenCV's 8-bit encodings
//! (`cv::cvtColor` with `COLOR_RGB2HLS`, `COLOR_RGB2XYZ`, `COLOR_RGB2Luv`
//! and their inverses on `CV_8U` images).
//!
//! - HLS: H is degrees / 2 (0..=180), L and S are scaled to 0..=255; the
//!   math is OpenCV's `RGB2HLS_f` / `HLS2RGB_f` in `f32`.
//! - XYZ: linear (no gamma) D65 matrices in OpenCV's 12-bit fixed point,
//!   `(sum + 2^11) >> 12` with saturation; Z above 255 saturates as it does
//!   in OpenCV.
//! - Luv: sRGB-gamma D65 L*u*v*, encoded as `L * 255 / 100`,
//!   `(u + 134) * 255 / 354` and `(v + 140) * 255 / 262`. The gamma curve is
//!   evaluated exactly where OpenCV interpolates tables, so a few values land
//!   one level away from OpenCV's.
//!
//! Every result rounds half to even and saturates, as `saturate_cast` does.

use crate::Rgb8;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::sync::OnceLock;

#[inline]
fn saturate_f32(value: f32) -> u8 {
    value.round_ties_even().clamp(0.0, 255.0) as u8
}

/// OpenCV's `RGB2HLS_b`.
pub(crate) fn rgb_to_encoded_hls(rgb: Rgb8) -> Rgb8 {
    let r = f32::from(rgb.r) * (1.0 / 255.0);
    let g = f32::from(rgb.g) * (1.0 / 255.0);
    let b = f32::from(rgb.b) * (1.0 / 255.0);
    let vmax = r.max(g).max(b);
    let vmin = r.min(g).min(b);
    let mut diff = vmax - vmin;
    let l = (vmax + vmin) * 0.5;
    let (mut h, mut s) = (0.0f32, 0.0f32);
    if diff > f32::EPSILON {
        s = if l < 0.5 {
            diff / (vmax + vmin)
        } else {
            diff / (2.0 - vmax - vmin)
        };
        diff = 60.0 / diff;
        h = if vmax == r {
            (g - b) * diff
        } else if vmax == g {
            (b - r) * diff + 120.0
        } else {
            (r - g) * diff + 240.0
        };
        if h < 0.0 {
            h += 360.0;
        }
    }
    Rgb8 {
        r: saturate_f32(h * 0.5),
        g: saturate_f32(l * 255.0),
        b: saturate_f32(s * 255.0),
    }
}

/// OpenCV's `HLS2RGB_b`; the hue wraps modulo 180.
pub(crate) fn encoded_hls_to_rgb(h: u8, l: u8, s: u8) -> Rgb8 {
    // Which of p2, p1, rising, falling each of B, G, R takes per sector.
    const SECTORS: [[usize; 3]; 6] = [
        [1, 3, 0],
        [1, 0, 2],
        [3, 0, 1],
        [0, 2, 1],
        [0, 1, 3],
        [2, 1, 0],
    ];
    let l = f32::from(l) * (1.0 / 255.0);
    let s = f32::from(s) * (1.0 / 255.0);
    let (b, g, r) = if s == 0.0 {
        (l, l, l)
    } else {
        let p2 = if l <= 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p1 = 2.0 * l - p2;
        let mut h = f32::from(h) * (6.0 / 180.0);
        while h >= 6.0 {
            h -= 6.0;
        }
        let sector = h.floor() as usize;
        h -= sector as f32;
        let tab = [p2, p1, p1 + (p2 - p1) * (1.0 - h), p1 + (p2 - p1) * h];
        let [bi, gi, ri] = SECTORS[sector];
        (tab[bi], tab[gi], tab[ri])
    };
    Rgb8 {
        r: saturate_f32(r * 255.0),
        g: saturate_f32(g * 255.0),
        b: saturate_f32(b * 255.0),
    }
}

/// OpenCV's `sRGB2XYZ_D65` in 12-bit fixed point (`RGB2XYZ_i`), rows X, Y, Z
/// over R, G, B.
pub(crate) const RGB_TO_XYZ_FIXED: [[i32; 3]; 3] =
    [[1689, 1465, 739], [871, 2929, 296], [79, 488, 3892]];
/// OpenCV's `XYZ2sRGB_D65` in 12-bit fixed point (`XYZ2RGB_i`), rows R, G, B
/// over X, Y, Z.
pub(crate) const XYZ_TO_RGB_FIXED: [[i32; 3]; 3] =
    [[13273, -6296, -2042], [-3970, 7684, 170], [228, -836, 4331]];

#[inline]
fn descale12(sum: i32) -> u8 {
    ((sum + (1 << 11)) >> 12).clamp(0, 255) as u8
}

#[inline]
fn fixed_3x3(m: &[[i32; 3]; 3], a: u8, b: u8, c: u8) -> [u8; 3] {
    let (a, b, c) = (i32::from(a), i32::from(b), i32::from(c));
    [
        descale12(m[0][0] * a + m[0][1] * b + m[0][2] * c),
        descale12(m[1][0] * a + m[1][1] * b + m[1][2] * c),
        descale12(m[2][0] * a + m[2][1] * b + m[2][2] * c),
    ]
}

/// RGB to XYZ (X, Y, Z in the R, G, B slots).
pub(crate) fn rgb_to_xyz8(rgb: Rgb8) -> Rgb8 {
    let [x, y, z] = fixed_3x3(&RGB_TO_XYZ_FIXED, rgb.r, rgb.g, rgb.b);
    Rgb8 { r: x, g: y, b: z }
}

/// XYZ (in the R, G, B slots) to RGB.
pub(crate) fn xyz8_to_rgb(xyz: Rgb8) -> Rgb8 {
    let [r, g, b] = fixed_3x3(&XYZ_TO_RGB_FIXED, xyz.r, xyz.g, xyz.b);
    Rgb8 { r, g, b }
}

pub(crate) const LUV_RGB_TO_XYZ: [[f32; 3]; 3] = [
    [0.412_453, 0.357_580, 0.180_423],
    [0.212_671, 0.715_160, 0.072_169],
    [0.019_334, 0.119_193, 0.950_227],
];
pub(crate) const LUV_XYZ_TO_RGB: [[f32; 3]; 3] = [
    [3.240_479, -1.537_15, -0.498_535],
    [-0.969_256, 1.875_991, 0.041_556],
    [0.055_648, -0.204_043, 1.057_311],
];
/// OpenCV's D65 white point.
const WHITE: [f32; 3] = [0.950_456, 1.0, 1.088_754];

fn white_uv() -> (f32, f32) {
    let d = WHITE[0] + 15.0 * WHITE[1] + 3.0 * WHITE[2];
    (4.0 * WHITE[0] / d, 9.0 * WHITE[1] / d)
}

fn srgb_decode(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn srgb_encode(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

/// The linear part of [`srgb_encode`] ends here.
pub(crate) const SRGB_ENCODE_LINEAR_LIMIT: f32 = 0.003_130_8;

/// [`srgb_encode`] of a value in `[0, 1]` times 255, rounded to a byte.
pub(crate) fn srgb_encode_byte(value: f32) -> u8 {
    saturate_f32(srgb_encode(value) * 255.0)
}

/// [`srgb_encode_byte`] over its power segment
/// (`SRGB_ENCODE_LINEAR_LIMIT < x <= 1`) as a table: the values are cut
/// into buckets of 256 per octave by their top bits (`bits >> 15`, from
/// `2^-9`), the byte rises by at most one across a bucket (its slope in
/// `ln x` is at most `255 / 2.4`, a bucket is `2^-8` wide), so
/// `base[i] + (bits >= step[i])` is the byte: `base` the bucket's first
/// value's byte, `step` the bit pattern where it rises (`i32::MAX` if it
/// does not). Built from [`srgb_encode`] itself, so it is the scalar
/// byte on every platform; `tests::srgb_encode_bytes_match_every_value`
/// checks every `f32` of the segment.
pub(crate) struct SrgbEncodeBytes {
    pub(crate) base: [u8; SRGB_ENCODE_BUCKETS],
    pub(crate) step: [u32; SRGB_ENCODE_BUCKETS],
}

/// `bits >> 15` of `2^-9`, the first bucket.
pub(crate) const SRGB_ENCODE_FIRST_BUCKET: i32 = 118 << 8;
/// Nine octaves up to `1.0`, whose own bucket is the last.
pub(crate) const SRGB_ENCODE_BUCKETS: usize = 9 * 256 + 1;

impl SrgbEncodeBytes {
    /// The byte of `value` in the power segment.
    #[inline]
    fn byte(&self, value: f32) -> u8 {
        let bits = value.to_bits();
        let index = (bits >> 15) as usize - SRGB_ENCODE_FIRST_BUCKET as usize;
        self.base[index] + u8::from(bits >= self.step[index])
    }

    /// [`srgb_encode_byte`] of `value` in `[0, 1]`: the linear part
    /// computed, the power part from the table.
    #[inline]
    pub(crate) fn encode(&self, value: f32) -> u8 {
        if value <= SRGB_ENCODE_LINEAR_LIMIT {
            saturate_f32(srgb_encode(value) * 255.0)
        } else {
            self.byte(value)
        }
    }
}

pub(crate) fn srgb_encode_bytes() -> &'static SrgbEncodeBytes {
    static TABLE: OnceLock<SrgbEncodeBytes> = OnceLock::new();
    TABLE.get_or_init(|| {
        let first = SRGB_ENCODE_LINEAR_LIMIT.to_bits() + 1;
        let last = 1.0f32.to_bits();
        let byte = |bits: u32| srgb_encode_byte(f32::from_bits(bits));
        let mut table = SrgbEncodeBytes {
            base: [0; SRGB_ENCODE_BUCKETS],
            step: [i32::MAX as u32; SRGB_ENCODE_BUCKETS],
        };
        for (index, (base, step)) in table.base.iter_mut().zip(&mut table.step).enumerate() {
            let low = ((SRGB_ENCODE_FIRST_BUCKET as u32 + index as u32) << 15).max(first);
            let high = (((SRGB_ENCODE_FIRST_BUCKET as u32 + index as u32 + 1) << 15) - 1).min(last);
            if low > high {
                continue;
            }
            *base = byte(low);
            if byte(high) == *base {
                continue;
            }
            // The first value above the base byte.
            let (mut below, mut above) = (low, high);
            while above - below > 1 {
                let middle = below + (above - below) / 2;
                if byte(middle) > *base {
                    above = middle;
                } else {
                    below = middle;
                }
            }
            *step = above;
        }
        table
    })
}

/// The private pieces of the L*u*v* conversions, for the RVV rows.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub(crate) mod luv_rvv_parts {
    pub(crate) const RGB_TO_XYZ: [[f32; 3]; 3] = super::LUV_RGB_TO_XYZ;
    pub(crate) const XYZ_TO_RGB: [[f32; 3]; 3] = super::LUV_XYZ_TO_RGB;

    pub(crate) fn white_uv() -> (f32, f32) {
        super::white_uv()
    }

    /// The linear value of an 8-bit sRGB channel.
    pub(crate) fn decode_byte(value: u8) -> f32 {
        super::srgb_decode(f32::from(value) * (1.0 / 255.0))
    }

    /// The 8-bit sRGB channel of a linear value in `0.0..=1.0`.
    pub(crate) fn encode_unit(value: f32) -> u8 {
        super::saturate_f32(super::srgb_encode(value) * 255.0)
    }

    /// `rgb_to_encoded_luv`'s `fy`.
    pub(crate) fn fy(y: f32) -> f32 {
        if y > 0.008_856 {
            y.cbrt()
        } else {
            7.787 * y + 16.0 / 116.0
        }
    }
}

/// What the lane kernels of the Luv conversions read: the sRGB decode of
/// the 256 byte values, as bit patterns, and the white point's `u'`, `v'`.
pub(crate) struct LuvLaneTables {
    pub(crate) linear: [u32; 256],
    pub(crate) un: f32,
    pub(crate) vn: f32,
}

pub(crate) fn luv_lane_tables() -> &'static LuvLaneTables {
    static TABLES: OnceLock<LuvLaneTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let (un, vn) = white_uv();
        let mut linear = [0u32; 256];
        for (value, bits) in linear.iter_mut().enumerate() {
            *bits = srgb_decode(value as f32 * (1.0 / 255.0)).to_bits();
        }
        LuvLaneTables { linear, un, vn }
    })
}

/// OpenCV's `RGB2Luv_f` with its 8-bit encoding (`RGB2Luv_b`).
pub(crate) fn rgb_to_encoded_luv(rgb: Rgb8) -> Rgb8 {
    let linear = [rgb.r, rgb.g, rgb.b].map(|v| srgb_decode(f32::from(v) * (1.0 / 255.0)));
    let [x, y, z] =
        LUV_RGB_TO_XYZ.map(|row| row[0] * linear[0] + row[1] * linear[1] + row[2] * linear[2]);
    let fy = if y > 0.008_856 {
        y.cbrt()
    } else {
        7.787 * y + 16.0 / 116.0
    };
    let l = 116.0 * fy - 16.0;
    let (un, vn) = white_uv();
    let d = (4.0 * 13.0) / (x + 15.0 * y + 3.0 * z).max(f32::EPSILON);
    let u = l * (x * d - 13.0 * un);
    let v = l * ((9.0 * 0.25) * y * d - 13.0 * vn);
    Rgb8 {
        r: saturate_f32(l * 2.55),
        g: saturate_f32(u * 0.720_339 + 96.525_42),
        b: saturate_f32(v * 0.973_282_44 + 136.259_54),
    }
}

/// OpenCV's 8-bit decoding (`Luv2RGB_b`) and `Luv2RGB_f`.
pub(crate) fn encoded_luv_to_rgb(l: u8, u: u8, v: u8) -> Rgb8 {
    let l = f32::from(l) * (100.0 / 255.0);
    let u = f32::from(u) * 1.388_235_3 - 134.0;
    let v = f32::from(v) * 1.027_451 - 140.0;
    let y = if l >= 8.0 {
        let t = (l + 16.0) * (1.0 / 116.0);
        t * t * t
    } else {
        l * (1.0 / 903.3)
    };
    let (un, vn) = white_uv();
    let up = 3.0 * (u + l * 13.0 * un);
    let vp = (0.25 / (v + l * 13.0 * vn)).clamp(-0.25, 0.25);
    // OpenCV's 8-bit path limits X and Z to [0, 2] (around the white
    // point) before the matrix.
    let x = (3.0 * up * vp * y).clamp(0.0, 2.0);
    let z = (y * (((12.0 * 13.0) * l - up) * vp - 5.0)).clamp(0.0, 2.0);
    let rgb = LUV_XYZ_TO_RGB.map(|row| row[0] * x + row[1] * y + row[2] * z);
    let bytes = srgb_encode_bytes();
    let [r, g, b] = rgb.map(|value| bytes.encode(value.clamp(0.0, 1.0)));
    Rgb8 { r, g, b }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table gives [`srgb_encode_byte`] for every `f32` of the power
    /// segment (every 61st under emulation, where `powf` is slow).
    #[test]
    fn srgb_encode_bytes_match_every_value() {
        let table = srgb_encode_bytes();
        let step = if cfg!(target_arch = "x86_64") { 1 } else { 61 };
        let first = SRGB_ENCODE_LINEAR_LIMIT.to_bits() + 1;
        let last = 1.0f32.to_bits();
        let mut bits = first;
        while bits <= last {
            let value = f32::from_bits(bits);
            assert_eq!(table.byte(value), srgb_encode_byte(value), "{value:e}");
            bits += step;
        }
        assert_eq!(table.byte(1.0), srgb_encode_byte(1.0));
    }
}
