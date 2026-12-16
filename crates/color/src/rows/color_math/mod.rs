use crate::{LabF32, LumaCoefficients, Rgb8};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::sync::OnceLock;
#[cfg(test)]
mod lab_lane_tests;
mod opencv_spaces;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub(crate) use opencv_spaces::luv_rvv_parts;
pub(crate) use opencv_spaces::{
    LUV_RGB_TO_XYZ, LUV_XYZ_TO_RGB, LuvLaneTables, RGB_TO_XYZ_FIXED, SRGB_ENCODE_BUCKETS,
    SRGB_ENCODE_FIRST_BUCKET, SRGB_ENCODE_LINEAR_LIMIT, SrgbEncodeBytes, XYZ_TO_RGB_FIXED,
    encoded_hls_to_rgb, encoded_luv_to_rgb, luv_lane_tables, rgb_to_encoded_hls,
    rgb_to_encoded_luv, rgb_to_xyz8, srgb_encode_bytes, xyz8_to_rgb,
};

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    (hue, saturation, max)
}

pub(crate) fn rgb_to_encoded_hsv(rgb: Rgb8) -> Rgb8 {
    rgb_to_encoded_hsv_with_tables(rgb, rgb_to_encoded_hsv_tables())
}

#[derive(Clone, Copy)]
pub(super) struct EncodedHsvTables {
    hue_ratio: &'static [u8; 3 * 511 * 256],
    saturation: &'static [u8; 256 * 256],
}

pub(super) fn rgb_to_encoded_hsv_tables() -> EncodedHsvTables {
    EncodedHsvTables {
        hue_ratio: encoded_hue_ratio_table(),
        saturation: encoded_saturation_table(),
    }
}

pub(super) fn rgb_to_encoded_hsv_with_tables(rgb: Rgb8, tables: EncodedHsvTables) -> Rgb8 {
    let max = rgb.r.max(rgb.g).max(rgb.b);
    let min = rgb.r.min(rgb.g).min(rgb.b);
    let delta = max.saturating_sub(min);
    let hue = if delta == 0 {
        0
    } else if max == rgb.r {
        encoded_hue_ratio_with_table(tables.hue_ratio, rgb.g as i16 - rgb.b as i16, delta, 0)
    } else if max == rgb.g {
        encoded_hue_ratio_with_table(tables.hue_ratio, rgb.b as i16 - rgb.r as i16, delta, 1)
    } else {
        encoded_hue_ratio_with_table(tables.hue_ratio, rgb.r as i16 - rgb.g as i16, delta, 2)
    };
    let saturation = if max == 0 {
        0
    } else {
        tables.saturation[delta as usize * 256 + max as usize]
    };
    Rgb8 {
        r: hue,
        g: saturation,
        b: max,
    }
}

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let lightness = (max + min) * 0.5;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let saturation = if delta == 0.0 {
        0.0
    } else {
        delta / (1.0 - (2.0 * lightness - 1.0).abs())
    };
    (hue, saturation, lightness)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Rgb8 {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Rgb8 {
        r: ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    }
}

pub(crate) fn encoded_hsv_to_rgb(h: u8, s: u8, v: u8) -> Rgb8 {
    let hue = &encoded_hue_table()[h as usize];
    let (chroma_product, m) = encoded_hsv_value_components(s, v);
    let x = hsv_x_byte(v, chroma_product, hue.x_factor_255);
    let (r, g, b) = match hue.sector {
        0 => (v, x, m),
        1 => (x, v, m),
        2 => (m, v, x),
        3 => (m, x, v),
        4 => (x, m, v),
        _ => (v, m, x),
    };
    Rgb8 { r, g, b }
}

pub(super) fn encoded_hsv_to_rgb_direct_hue(h: u8, s: u8, v: u8) -> Rgb8 {
    let hue = encoded_hue_direct(h);
    let (chroma_product, m) = encoded_hsv_value_components(s, v);
    let x = hsv_x_byte(v, chroma_product, hue.x_factor_255);
    let (r, g, b) = match hue.sector {
        0 => (v, x, m),
        1 => (x, v, m),
        2 => (m, v, x),
        3 => (m, x, v),
        4 => (x, m, v),
        _ => (v, m, x),
    };
    Rgb8 { r, g, b }
}

pub fn rgb_to_ycbcr(rgb: Rgb8) -> Rgb8 {
    Rgb8 {
        r: bt601_i32_to_u8(19_595 * rgb.r as i32 + 38_470 * rgb.g as i32 + 7_471 * rgb.b as i32),
        g: bt601_i32_to_u8(
            8_388_608 - 11_059 * rgb.r as i32 - 21_709 * rgb.g as i32 + 32_768 * rgb.b as i32,
        ),
        b: bt601_i32_to_u8(
            8_388_608 + 32_768 * rgb.r as i32 - 27_439 * rgb.g as i32 - 5_329 * rgb.b as i32,
        ),
    }
}

#[inline]
pub(super) fn rgb_to_ycbcr_centered_postshift(rgb: Rgb8) -> Rgb8 {
    let r = i32::from(rgb.r);
    let g = i32::from(rgb.g);
    let b = i32::from(rgb.b);
    let dr = r - g;
    let db = b - g;
    let y = g + ((19_595 * dr + 7_471 * db + 32_768) >> 16);
    let cb = 128 + (((db << 15) - 11_059 * dr + 32_768) >> 16);
    let cr = 128 + (((dr << 15) - 5_329 * db + 32_768) >> 16);
    Rgb8 {
        r: y.clamp(0, 255) as u8,
        g: cb.clamp(0, 255) as u8,
        b: cr.clamp(0, 255) as u8,
    }
}

pub fn ycbcr_to_rgb(ycbcr: Rgb8) -> Rgb8 {
    let y = (ycbcr.r as i32) << 16;
    let cb = ycbcr.g as i32 - 128;
    let cr = ycbcr.b as i32 - 128;
    Rgb8 {
        r: bt601_i32_to_u8(y + 91_881 * cr),
        g: bt601_i32_to_u8(y - 22_553 * cb - 46_802 * cr),
        b: bt601_i32_to_u8(y + 116_130 * cb),
    }
}

pub fn rgb8_to_luma(rgb: Rgb8, coefficients: LumaCoefficients) -> u8 {
    match coefficients {
        LumaCoefficients::Rec601 => eidos_frame::packed_luma_rgb_rounded(rgb.r, rgb.g, rgb.b),
        LumaCoefficients::Rec709 => {
            (0.2126 * rgb.r as f32 + 0.7152 * rgb.g as f32 + 0.0722 * rgb.b as f32)
                .round()
                .clamp(0.0, 255.0) as u8
        }
        LumaCoefficients::Average => ((rgb.r as u16 + rgb.g as u16 + rgb.b as u16 + 1) / 3) as u8,
    }
}

pub fn rgb8_to_lab(rgb: Rgb8) -> LabF32 {
    let xyz = rgb_to_xyz_tables();
    let x = xyz.x_r[rgb.r as usize] + xyz.x_g[rgb.g as usize] + xyz.x_b[rgb.b as usize];
    let y = xyz.y_r[rgb.r as usize] + xyz.y_g[rgb.g as usize] + xyz.y_b[rgb.b as usize];
    let z = xyz.z_r[rgb.r as usize] + xyz.z_g[rgb.g as usize] + xyz.z_b[rgb.b as usize];
    let fx = lab_f(x);
    let fy = lab_f(y);
    let fz = lab_f(z);
    LabF32 {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

pub(super) fn rgb_to_encoded_lab_fixed_tables() -> (
    &'static [i32; UNIT_LOOKUP_LEN],
    &'static RgbToXyzUnitIndexTables,
    &'static EncodedLabChannelTables,
) {
    (
        lab_f_fixed_table(),
        rgb_to_xyz_unit_index_tables(),
        encoded_lab_channel_tables(),
    )
}

pub(super) fn rgb_to_encoded_lab_fixed_with_tables(
    rgb: Rgb8,
    lab_f: &[i32; UNIT_LOOKUP_LEN],
    xyz: &RgbToXyzUnitIndexTables,
    encode: &EncodedLabChannelTables,
) -> Rgb8 {
    let r = rgb.r as usize;
    let g = rgb.g as usize;
    let b = rgb.b as usize;
    let x_index = fixed_unit_lookup_index(xyz.x_r[r] + xyz.x_g[g] + xyz.x_b[b]);
    let y_index = fixed_unit_lookup_index(xyz.y_r[r] + xyz.y_g[g] + xyz.y_b[b]);
    let z_index = fixed_unit_lookup_index(xyz.z_r[r] + xyz.z_g[g] + xyz.z_b[b]);
    let fx = lab_f[x_index];
    let fy = lab_f[y_index];
    let fz = lab_f[z_index];
    Rgb8 {
        r: encode.l[y_index],
        g: encode.a[lab_diff_index(fx - fy)],
        b: encode.b[lab_diff_index(fy - fz)],
    }
}

pub fn lab_to_rgb8(lab: LabF32) -> Rgb8 {
    let fy = (lab.l + 16.0) / 116.0;
    let fx = fy + lab.a / 500.0;
    let fz = fy - lab.b / 200.0;
    let x = 0.950_47 * lab_f_inv(fx);
    let y = lab_f_inv(fy);
    let z = 1.088_83 * lab_f_inv(fz);
    let r = 3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z;
    let g = -0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z;
    let b = 0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z;
    Rgb8 {
        r: linear_to_srgb(r),
        g: linear_to_srgb(g),
        b: linear_to_srgb(b),
    }
}

#[allow(dead_code)]
pub(crate) fn encoded_lab_to_rgb8(l: u8, a: u8, b: u8) -> Rgb8 {
    let tables = encoded_lab_tables();
    let srgb = linear_to_srgb_unit_table();
    encoded_lab_to_rgb8_with_tables(l, a, b, tables, srgb)
}

pub(super) fn encoded_lab_to_rgb8_with_tables(
    l: u8,
    a: u8,
    b: u8,
    tables: &EncodedLabTables,
    srgb: &[u8; UNIT_LOOKUP_LEN],
) -> Rgb8 {
    let l_index = l as usize;
    let a_index = a as usize;
    let b_index = b as usize;
    let xy = tables.xy[l_index * 256 + a_index];
    let z = tables.z[l_index * 256 + b_index];
    let (xy_r, xy_g, xy_b) = unbiased_linear_rgb_unit_index(xy, XY_BIAS);
    let (z_r, z_g, z_b) = unbiased_linear_rgb_unit_index(z, Z_BIAS);
    Rgb8 {
        r: srgb[fixed_unit_lookup_index(xy_r + z_r)],
        g: srgb[fixed_unit_lookup_index(xy_g + z_g)],
        b: srgb[fixed_unit_lookup_index(xy_b + z_b)],
    }
}

fn srgb_to_linear(value: u8) -> f32 {
    let value = value as f32 / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn encoded_hue_ratio_with_table(
    table: &[u8; 3 * 511 * 256],
    diff: i16,
    delta: u8,
    sector: usize,
) -> u8 {
    table[((sector * 511 + (diff + 255) as usize) * 256) + delta as usize]
}

fn encoded_hue_ratio_table() -> &'static [u8; 3 * 511 * 256] {
    static TABLE: OnceLock<Box<[u8; 3 * 511 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 3 * 511 * 256]);
        for sector in 0..3 {
            let offset = (sector * 2) as f32;
            for diff in -255..=255 {
                for delta in 1..256 {
                    let ratio = diff as f32 / delta as f32 + offset;
                    table[((sector * 511 + (diff + 255) as usize) * 256) + delta] =
                        ((60.0 * ratio.rem_euclid(6.0) / 360.0) * 255.0)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                }
            }
        }
        table
    })
}

fn encoded_saturation_table() -> &'static [u8; 256 * 256] {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for delta in 0..256 {
            for max in 1..256 {
                table[delta * 256 + max] = ((delta as f32 / max as f32) * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
        table
    })
}

#[inline]
fn encoded_hsv_value_components(s: u8, v: u8) -> (u32, u8) {
    let value = u32::from(v);
    let chroma_product = value * u32::from(s);
    let rounded_chroma = (chroma_product + 127) / 255;
    debug_assert!(rounded_chroma <= value);
    let m = (value - rounded_chroma) as u8;
    (chroma_product, m)
}

fn hsv_x_byte(value: u8, chroma_product: u32, x_factor_255: u16) -> u8 {
    let value = value as u32;
    let inverse_x_factor = 255 - u32::from(x_factor_255);
    let rounded_reduction = (chroma_product * inverse_x_factor + 32_512) / 65_025;
    debug_assert!(rounded_reduction <= value);
    (value - rounded_reduction) as u8
}

fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

// Conservative bounds use |r-g|, |b-g| <= 255 and leave room for the
// correction's 32,768 rounding bias before its fixed-point shift.
const RGB_TO_YCBCR_Y_CORRECTION_ABS_BOUND: i32 = (19_595 + 7_471) * 255;
const RGB_TO_YCBCR_CB_CORRECTION_ABS_BOUND: i32 = (32_768 + 11_059) * 255;
const RGB_TO_YCBCR_CR_CORRECTION_ABS_BOUND: i32 = (32_768 + 5_329) * 255;
const _: () = {
    assert!(RGB_TO_YCBCR_Y_CORRECTION_ABS_BOUND <= i32::MAX - 32_768);
    assert!(RGB_TO_YCBCR_CB_CORRECTION_ABS_BOUND <= i32::MAX - 32_768);
    assert!(RGB_TO_YCBCR_CR_CORRECTION_ABS_BOUND <= i32::MAX - 32_768);
};

#[cfg(test)]
mod rgb_to_ycbcr_centered_tests {
    use super::*;

    #[test]
    fn public_and_centered_rgb_to_ycbcr_match_frozen_legacy_for_every_rgb8_value() {
        let mut cases = 0_u64;
        for r in 0..=u8::MAX {
            for g in 0..=u8::MAX {
                for b in 0..=u8::MAX {
                    let rgb = Rgb8 { r, g, b };
                    let expected = frozen_legacy_rgb_to_ycbcr(rgb);
                    let public = rgb_to_ycbcr(rgb);
                    if public != expected {
                        panic!(
                            "public RGB-to-YCbCr mismatch for ({r}, {g}, {b}): \
                             {public:?} != {expected:?}"
                        );
                    }
                    let centered = rgb_to_ycbcr_centered_postshift(rgb);
                    if centered != expected {
                        panic!(
                            "centered RGB-to-YCbCr mismatch for ({r}, {g}, {b}): \
                             {centered:?} != {expected:?}"
                        );
                    }
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 16_777_216);
    }

    #[test]
    fn centered_rgb_to_ycbcr_correction_bounds_fit_i32_with_rounding_headroom() {
        for bound in [
            RGB_TO_YCBCR_Y_CORRECTION_ABS_BOUND,
            RGB_TO_YCBCR_CB_CORRECTION_ABS_BOUND,
            RGB_TO_YCBCR_CR_CORRECTION_ABS_BOUND,
        ] {
            assert!(bound <= i32::MAX - 32_768);
            assert!(-bound >= i32::MIN + 32_768);
        }
    }

    // Frozen verbatim from the accepted Y1 implementation. Keep the original
    // coefficient expansion here so this remains an independent oracle for
    // subsequent algebraic rewrites.
    fn frozen_legacy_rgb_to_ycbcr(rgb: Rgb8) -> Rgb8 {
        Rgb8 {
            r: bt601_i32_to_u8(
                19_595 * rgb.r as i32 + 38_470 * rgb.g as i32 + 7_471 * rgb.b as i32,
            ),
            g: bt601_i32_to_u8(
                8_388_608 - 11_059 * rgb.r as i32 - 21_709 * rgb.g as i32 + 32_768 * rgb.b as i32,
            ),
            b: bt601_i32_to_u8(
                8_388_608 + 32_768 * rgb.r as i32 - 27_439 * rgb.g as i32 - 5_329 * rgb.b as i32,
            ),
        }
    }
}

#[derive(Clone, Copy)]
struct EncodedHue {
    sector: u8,
    x_factor_255: u16,
}

fn encoded_hue_table() -> &'static [EncodedHue; 256] {
    static TABLE: OnceLock<[EncodedHue; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [EncodedHue {
            sector: 0,
            x_factor_255: 0,
        }; 256];
        for (h, entry) in table.iter_mut().enumerate() {
            let hue = (h as f32 / 255.0 * 360.0).rem_euclid(360.0);
            let sector = if hue < 60.0 {
                0
            } else if hue < 120.0 {
                1
            } else if hue < 180.0 {
                2
            } else if hue < 240.0 {
                3
            } else if hue < 300.0 {
                4
            } else {
                5
            };
            *entry = EncodedHue {
                sector,
                x_factor_255: ((1.0 - ((hue / 60.0).rem_euclid(2.0) - 1.0).abs()) * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u16,
            };
        }
        table
    })
}

#[inline]
fn encoded_hue_direct(h: u8) -> EncodedHue {
    let scaled = u16::from(h) * 6;
    let unwrapped_sector = scaled / 255;
    let sector_offset = scaled - unwrapped_sector * 255;
    let x_factor_255 = if unwrapped_sector & 1 == 0 {
        sector_offset
    } else {
        255 - sector_offset
    };
    EncodedHue {
        sector: if unwrapped_sector == 6 {
            0
        } else {
            unwrapped_sector as u8
        },
        x_factor_255,
    }
}

pub(super) struct RgbToXyzTables {
    x_r: [f32; 256],
    x_g: [f32; 256],
    x_b: [f32; 256],
    y_r: [f32; 256],
    y_g: [f32; 256],
    y_b: [f32; 256],
    z_r: [f32; 256],
    z_g: [f32; 256],
    z_b: [f32; 256],
}

pub(super) fn rgb_to_xyz_tables() -> &'static RgbToXyzTables {
    static TABLES: OnceLock<RgbToXyzTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let srgb = srgb_to_linear_table();
        let mut tables = RgbToXyzTables {
            x_r: [0.0; 256],
            x_g: [0.0; 256],
            x_b: [0.0; 256],
            y_r: [0.0; 256],
            y_g: [0.0; 256],
            y_b: [0.0; 256],
            z_r: [0.0; 256],
            z_g: [0.0; 256],
            z_b: [0.0; 256],
        };
        for (value, &linear) in srgb.iter().enumerate().take(256) {
            let [[x_r, x_g, x_b], [y_r, y_g, y_b], [z_r, z_g, z_b]] = LINEAR_RGB_TO_XYZ;
            let [x_white, y_white, z_white] = XYZ_WHITE;
            tables.x_r[value] = x_r * linear / x_white;
            tables.x_g[value] = x_g * linear / x_white;
            tables.x_b[value] = x_b * linear / x_white;
            tables.y_r[value] = y_r * linear / y_white;
            tables.y_g[value] = y_g * linear / y_white;
            tables.y_b[value] = y_b * linear / y_white;
            tables.z_r[value] = z_r * linear / z_white;
            tables.z_g[value] = z_g * linear / z_white;
            tables.z_b[value] = z_b * linear / z_white;
        }
        tables
    })
}

/// Linear sRGB to XYZ, rows `x`, `y`, `z` and columns `r`, `g`, `b`.
const LINEAR_RGB_TO_XYZ: [[f32; 3]; 3] = [
    [0.412_456_4, 0.357_576_1, 0.180_437_5],
    [0.212_672_9, 0.715_152_2, 0.072_175],
    [0.019_333_9, 0.119_192, 0.950_304_1],
];
/// The D65 white point the XYZ tables normalize by (`y` divides exactly).
const XYZ_WHITE: [f32; 3] = [0.950_47, 1.0, 1.088_83];

pub(super) struct RgbToXyzUnitIndexTables {
    x_r: [i32; 256],
    x_g: [i32; 256],
    x_b: [i32; 256],
    y_r: [i32; 256],
    y_g: [i32; 256],
    y_b: [i32; 256],
    z_r: [i32; 256],
    z_g: [i32; 256],
    z_b: [i32; 256],
}

fn rgb_to_xyz_unit_index_tables() -> &'static RgbToXyzUnitIndexTables {
    static TABLES: OnceLock<RgbToXyzUnitIndexTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let xyz = rgb_to_xyz_tables();
        let mut tables = RgbToXyzUnitIndexTables {
            x_r: [0; 256],
            x_g: [0; 256],
            x_b: [0; 256],
            y_r: [0; 256],
            y_g: [0; 256],
            y_b: [0; 256],
            z_r: [0; 256],
            z_g: [0; 256],
            z_b: [0; 256],
        };
        for value in 0..256 {
            tables.x_r[value] = linear_unit_index_contribution(xyz.x_r[value]);
            tables.x_g[value] = linear_unit_index_contribution(xyz.x_g[value]);
            tables.x_b[value] = linear_unit_index_contribution(xyz.x_b[value]);
            tables.y_r[value] = linear_unit_index_contribution(xyz.y_r[value]);
            tables.y_g[value] = linear_unit_index_contribution(xyz.y_g[value]);
            tables.y_b[value] = linear_unit_index_contribution(xyz.y_b[value]);
            tables.z_r[value] = linear_unit_index_contribution(xyz.z_r[value]);
            tables.z_g[value] = linear_unit_index_contribution(xyz.z_g[value]);
            tables.z_b[value] = linear_unit_index_contribution(xyz.z_b[value]);
        }
        tables
    })
}

pub(super) struct EncodedLabChannelTables {
    l: Box<[u8; UNIT_LOOKUP_LEN]>,
    a: Box<[u8; LAB_DIFF_LOOKUP_LEN]>,
    b: Box<[u8; LAB_DIFF_LOOKUP_LEN]>,
}

fn encoded_lab_channel_tables() -> &'static EncodedLabChannelTables {
    static TABLES: OnceLock<EncodedLabChannelTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let lab_f = lab_f_fixed_table();
        let mut l = Box::new([0; UNIT_LOOKUP_LEN]);
        for (index, value) in l.iter_mut().enumerate() {
            *value = round_fixed_to_u8(
                i64::from(116 * lab_f[index] - 16 * LAB_F_FIXED_SCALE) * 255,
                100,
            );
        }
        let mut a = Box::new([0; LAB_DIFF_LOOKUP_LEN]);
        let mut b = Box::new([0; LAB_DIFF_LOOKUP_LEN]);
        for index in 0..LAB_DIFF_LOOKUP_LEN {
            let diff = index as i32 - LAB_DIFF_LOOKUP_OFFSET;
            a[index] = round_fixed_to_u8(i64::from(500 * diff + 128 * LAB_F_FIXED_SCALE), 1);
            b[index] = round_fixed_to_u8(i64::from(200 * diff + 128 * LAB_F_FIXED_SCALE), 1);
        }
        EncodedLabChannelTables { l, a, b }
    })
}

#[inline]
fn lab_diff_index(diff: i32) -> usize {
    (diff + LAB_DIFF_LOOKUP_OFFSET).clamp(0, (LAB_DIFF_LOOKUP_LEN - 1) as i32) as usize
}

#[derive(Clone, Copy)]
struct BiasedLinearRgbUnitIndex {
    r: u16,
    g: u16,
    b: u16,
}

pub(super) struct EncodedLabTables {
    xy: Box<[BiasedLinearRgbUnitIndex; 256 * 256]>,
    z: Box<[BiasedLinearRgbUnitIndex; 256 * 256]>,
}

pub(super) fn encoded_lab_tables() -> &'static EncodedLabTables {
    static TABLES: OnceLock<EncodedLabTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut xy = Box::new([BiasedLinearRgbUnitIndex { r: 0, g: 0, b: 0 }; 256 * 256]);
        let mut z = Box::new([BiasedLinearRgbUnitIndex { r: 0, g: 0, b: 0 }; 256 * 256]);
        for l in 0..256 {
            let fy = (l as f32 * 100.0 / 255.0 + 16.0) / 116.0;
            let y = lab_f_inv(fy);
            for a in 0..256 {
                let x = 0.950_47 * lab_f_inv(fy + (a as f32 - 128.0) / 500.0);
                xy[l * 256 + a] = biased_linear_rgb_unit_index(
                    linear_unit_index_contribution(3.240_454_2 * x - 1.537_138_5 * y),
                    linear_unit_index_contribution(-0.969_266 * x + 1.876_010_8 * y),
                    linear_unit_index_contribution(0.055_643_4 * x - 0.204_025_9 * y),
                    XY_BIAS,
                );
            }
            for b in 0..256 {
                let z_value = 1.088_83 * lab_f_inv(fy - (b as f32 - 128.0) / 200.0);
                z[l * 256 + b] = biased_linear_rgb_unit_index(
                    linear_unit_index_contribution(-0.498_531_4 * z_value),
                    linear_unit_index_contribution(0.041_556 * z_value),
                    linear_unit_index_contribution(1.057_225_2 * z_value),
                    Z_BIAS,
                );
            }
        }
        EncodedLabTables { xy, z }
    })
}

fn srgb_to_linear_table() -> &'static [f32; 256] {
    static TABLE: OnceLock<[f32; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0.0; 256];
        for (value, linear) in table.iter_mut().enumerate() {
            *linear = srgb_to_linear(value as u8);
        }
        table
    })
}

fn linear_to_srgb(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let srgb = if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

const UNIT_LOOKUP_LEN: usize = 8_192;
const UNIT_LOOKUP_MAX_INDEX: f32 = (UNIT_LOOKUP_LEN - 1) as f32;
const LAB_F_FIXED_SCALE: i32 = 32_768;
const LAB_DIFF_LOOKUP_OFFSET: i32 = LAB_F_FIXED_SCALE;
const LAB_DIFF_LOOKUP_LEN: usize = (LAB_F_FIXED_SCALE as usize) * 2 + 1;
const XY_BIAS: (i32, i32, i32) = (-2_451, -1_381, -1_493);
const Z_BIAS: (i32, i32, i32) = (-19_612, -30, -769);

#[inline]
fn linear_unit_index_contribution(value: f32) -> i32 {
    (value * UNIT_LOOKUP_MAX_INDEX).round() as i32
}

#[inline]
fn fixed_unit_lookup_index(value: i32) -> usize {
    value.clamp(0, (UNIT_LOOKUP_LEN - 1) as i32) as usize
}

#[inline]
fn biased_linear_rgb_unit_index(
    r: i32,
    g: i32,
    b: i32,
    bias: (i32, i32, i32),
) -> BiasedLinearRgbUnitIndex {
    BiasedLinearRgbUnitIndex {
        r: (r - bias.0) as u16,
        g: (g - bias.1) as u16,
        b: (b - bias.2) as u16,
    }
}

#[inline]
fn unbiased_linear_rgb_unit_index(
    value: BiasedLinearRgbUnitIndex,
    bias: (i32, i32, i32),
) -> (i32, i32, i32) {
    (
        i32::from(value.r) + bias.0,
        i32::from(value.g) + bias.1,
        i32::from(value.b) + bias.2,
    )
}

#[inline]
fn round_fixed_to_u8(numerator: i64, extra_denominator: i64) -> u8 {
    let denominator = i64::from(LAB_F_FIXED_SCALE) * extra_denominator;
    let rounded = if numerator >= 0 {
        (numerator + denominator / 2) / denominator
    } else {
        (numerator - denominator / 2) / denominator
    };
    rounded.clamp(0, 255) as u8
}

pub(super) fn lab_f_fixed_table() -> &'static [i32; UNIT_LOOKUP_LEN] {
    static TABLE: OnceLock<Box<[i32; UNIT_LOOKUP_LEN]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; UNIT_LOOKUP_LEN]);
        for (index, value) in table.iter_mut().enumerate() {
            *value = (lab_f(index as f32 / UNIT_LOOKUP_MAX_INDEX) * LAB_F_FIXED_SCALE as f32)
                .round() as i32;
        }
        table
    })
}

/// The fixed-point Lab tables reshaped for lanes.
pub(super) struct LabLaneTables {
    /// [`srgb_to_linear_table`] as bit patterns.
    pub(super) linear: [u32; 256],
    /// `round(linear * scale[i][c])` is exactly the scalar unit-index
    /// contribution of channel `c` to `x`, `y` or `z` for all 256 values
    /// (`fused_xyz_scales_reproduce_the_unit_index_tables`).
    pub(super) scale: [[f32; 3]; 3],
    /// [`lab_f_fixed_table`], whose entries are in `0..=LAB_F_FIXED_SCALE`.
    pub(super) lab_f: Box<[u32; UNIT_LOOKUP_LEN]>,
}

pub(super) fn lab_lane_tables() -> &'static LabLaneTables {
    static TABLES: OnceLock<LabLaneTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut tables = LabLaneTables {
            linear: [0; 256],
            scale: [[0.0; 3]; 3],
            lab_f: Box::new([0; UNIT_LOOKUP_LEN]),
        };
        for (bits, linear) in tables.linear.iter_mut().zip(srgb_to_linear_table()) {
            *bits = linear.to_bits();
        }
        for (scale, (row, white)) in tables
            .scale
            .iter_mut()
            .zip(LINEAR_RGB_TO_XYZ.iter().zip(XYZ_WHITE))
        {
            for (scale, coefficient) in scale.iter_mut().zip(row) {
                *scale = coefficient / white * UNIT_LOOKUP_MAX_INDEX;
            }
        }
        for (lane, &value) in tables.lab_f.iter_mut().zip(lab_f_fixed_table().iter()) {
            *lane = u32::try_from(value).expect("cube roots are non-negative");
        }
        tables
    })
}

/// Constants of the encoded Lab tables, for kernels that recompute them.
pub(super) mod lab_constants {
    pub(in crate::rows) const UNIT_LOOKUP_MAX: i32 = super::UNIT_LOOKUP_LEN as i32 - 1;
    pub(in crate::rows) const UNIT_LOOKUP_MAX_INDEX: f32 = super::UNIT_LOOKUP_MAX_INDEX;
}

pub(super) fn linear_to_srgb_unit_table() -> &'static [u8; UNIT_LOOKUP_LEN] {
    static TABLE: OnceLock<Box<[u8; UNIT_LOOKUP_LEN]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; UNIT_LOOKUP_LEN]);
        for (index, value) in table.iter_mut().enumerate() {
            *value = linear_to_srgb(index as f32 / UNIT_LOOKUP_MAX_INDEX);
        }
        table
    })
}

fn lab_f(value: f32) -> f32 {
    if value > 0.008_856 {
        value.cbrt()
    } else {
        7.787 * value + 16.0 / 116.0
    }
}

fn lab_f_inv(value: f32) -> f32 {
    let value3 = value * value * value;
    if value3 > 0.008_856 {
        value3
    } else {
        (value - 16.0 / 116.0) / 7.787
    }
}

#[cfg(test)]
mod encoded_hsv_direct_value_tests {
    use super::*;

    #[derive(Clone, Copy)]
    struct LegacyEncodedHsvValue {
        chroma_product: u32,
        m: u8,
    }

    #[test]
    fn direct_value_components_match_every_legacy_table_entry() {
        let legacy = legacy_encoded_hsv_value_table();
        assert_eq!(core::mem::size_of_val(legacy), 512 * 1024);

        let mut cases = 0_u64;
        for s in 0..=u8::MAX {
            for v in 0..=u8::MAX {
                let actual = encoded_hsv_value_components(s, v);
                let expected = legacy[s as usize * 256 + v as usize];
                assert_eq!(actual, (expected.chroma_product, expected.m));
                cases += 1;
            }
        }
        assert_eq!(cases, 65_536);
    }

    #[test]
    fn direct_hue_components_match_every_table_entry() {
        let table = encoded_hue_table();
        for h in 0..=u8::MAX {
            let actual = encoded_hue_direct(h);
            let expected = table[h as usize];
            assert_eq!(
                (actual.sector, actual.x_factor_255),
                (expected.sector, expected.x_factor_255),
                "encoded hue mismatch for {h}"
            );
        }
    }

    #[test]
    fn direct_encoded_hsv_to_rgb_matches_legacy_for_every_hsv8_value() {
        let legacy = legacy_encoded_hsv_value_table();
        let mut cases = 0_u64;
        for h in 0..=u8::MAX {
            for s in 0..=u8::MAX {
                for v in 0..=u8::MAX {
                    let actual = encoded_hsv_to_rgb(h, s, v);
                    let direct_hue = encoded_hsv_to_rgb_direct_hue(h, s, v);
                    let expected = legacy_encoded_hsv_to_rgb(h, s, v, legacy);
                    if actual != expected {
                        panic!(
                            "HSV-to-RGB mismatch for ({h}, {s}, {v}): {actual:?} != {expected:?}"
                        );
                    }
                    if direct_hue != expected {
                        panic!(
                            "direct-hue HSV-to-RGB mismatch for ({h}, {s}, {v}): {direct_hue:?} != {expected:?}"
                        );
                    }
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 16_777_216);
    }

    fn legacy_encoded_hsv_to_rgb(
        h: u8,
        s: u8,
        v: u8,
        values: &[LegacyEncodedHsvValue; 256 * 256],
    ) -> Rgb8 {
        let hue = &encoded_hue_table()[h as usize];
        let value = &values[s as usize * 256 + v as usize];
        let x = legacy_hsv_x_byte(v, value.chroma_product, hue.x_factor_255);
        let (r, g, b) = match hue.sector {
            0 => (v, x, value.m),
            1 => (x, v, value.m),
            2 => (value.m, v, x),
            3 => (value.m, x, v),
            4 => (x, value.m, v),
            _ => (v, value.m, x),
        };
        Rgb8 { r, g, b }
    }

    fn legacy_hsv_x_byte(value: u8, chroma_product: u32, x_factor_255: u16) -> u8 {
        let value = value as u32;
        let x_factor = x_factor_255 as u32;
        ((value * 65_025 - chroma_product * 255 + chroma_product * x_factor + 32_512) / 65_025)
            .min(255) as u8
    }

    fn legacy_encoded_hsv_value_table() -> &'static [LegacyEncodedHsvValue; 256 * 256] {
        static TABLE: OnceLock<Box<[LegacyEncodedHsvValue; 256 * 256]>> = OnceLock::new();
        TABLE.get_or_init(|| {
            let mut table = Box::new(
                [LegacyEncodedHsvValue {
                    chroma_product: 0,
                    m: 0,
                }; 256 * 256],
            );
            for s in 0..256 {
                for v in 0..256 {
                    let chroma_product = (v * s) as u32;
                    table[s * 256 + v] = LegacyEncodedHsvValue {
                        chroma_product,
                        m: (((v * 255 - v * s) + 127) / 255) as u8,
                    };
                }
            }
            table
        })
    }
}
