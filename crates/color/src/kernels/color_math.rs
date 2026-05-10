use crate::{LabF32, LumaCoefficients, Rgb8};
use std::sync::OnceLock;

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

pub fn rgb_to_encoded_hsv(rgb: Rgb8) -> Rgb8 {
    let max = rgb.r.max(rgb.g).max(rgb.b);
    let min = rgb.r.min(rgb.g).min(rgb.b);
    let delta = max.saturating_sub(min);
    let hue = if delta == 0 {
        0
    } else if max == rgb.r {
        encoded_hue_ratio(rgb.g as i16 - rgb.b as i16, delta, 0)
    } else if max == rgb.g {
        encoded_hue_ratio(rgb.b as i16 - rgb.r as i16, delta, 1)
    } else {
        encoded_hue_ratio(rgb.r as i16 - rgb.g as i16, delta, 2)
    };
    let saturation = if max == 0 {
        0
    } else {
        encoded_saturation_table()[delta as usize * 256 + max as usize]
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

pub fn encoded_hsv_to_rgb(h: u8, s: u8, v: u8) -> Rgb8 {
    let hue = &encoded_hue_table()[h as usize];
    let value = &encoded_hsv_value_tables()[s as usize * 256 + v as usize];
    let x = hsv_x_byte(v, value.chroma_product, hue.x_factor_255);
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
        LumaCoefficients::Rec601 => {
            ((77u16 * rgb.r as u16 + 150u16 * rgb.g as u16 + 29u16 * rgb.b as u16 + 128) >> 8) as u8
        }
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

pub fn rgb_to_encoded_lab(rgb: Rgb8) -> Rgb8 {
    let xyz = rgb_to_xyz_rg_tables();
    let lab_f = lab_f_unit_table();
    rgb_to_encoded_lab_with_tables(rgb, xyz, lab_f)
}

pub(super) fn rgb_to_encoded_lab_with_tables(
    rgb: Rgb8,
    xyz: &RgbToXyzRgTables,
    lab_f: &[f32; UNIT_LOOKUP_LEN],
) -> Rgb8 {
    let rg_index = ((rgb.r as usize) << 8) | rgb.g as usize;
    let rg = xyz.rg[rg_index];
    let x = rg.x + xyz.x_b[rgb.b as usize];
    let y = rg.y + xyz.y_b[rgb.b as usize];
    let z = rg.z + xyz.z_b[rgb.b as usize];
    let fx = lab_f[unit_lookup_index(x)];
    let fy = lab_f[unit_lookup_index(y)];
    let fz = lab_f[unit_lookup_index(z)];
    Rgb8 {
        r: round_to_u8((116.0 * fy - 16.0) * 2.55),
        g: round_to_u8(500.0 * (fx - fy) + 128.0),
        b: round_to_u8(200.0 * (fy - fz) + 128.0),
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
pub fn encoded_lab_to_rgb8(l: u8, a: u8, b: u8) -> Rgb8 {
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
    Rgb8 {
        r: srgb[unit_lookup_index(xy.r + z.r)],
        g: srgb[unit_lookup_index(xy.g + z.g)],
        b: srgb[unit_lookup_index(xy.b + z.b)],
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

fn encoded_hue_ratio(diff: i16, delta: u8, sector: usize) -> u8 {
    encoded_hue_ratio_table()[((sector * 511 + (diff + 255) as usize) * 256) + delta as usize]
}

fn encoded_hue_ratio_table() -> &'static Box<[u8; 3 * 511 * 256]> {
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

fn encoded_saturation_table() -> &'static Box<[u8; 256 * 256]> {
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

#[derive(Clone, Copy)]
struct EncodedHsvValue {
    chroma_product: u32,
    m: u8,
}

fn encoded_hsv_value_tables() -> &'static Box<[EncodedHsvValue; 256 * 256]> {
    static TABLE: OnceLock<Box<[EncodedHsvValue; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new(
            [EncodedHsvValue {
                chroma_product: 0,
                m: 0,
            }; 256 * 256],
        );
        for s in 0..256 {
            for v in 0..256 {
                let chroma_product = (v * s) as u32;
                table[s * 256 + v] = EncodedHsvValue {
                    chroma_product,
                    m: (((v * 255 - v * s) + 127) / 255) as u8,
                };
            }
        }
        table
    })
}

fn hsv_x_byte(value: u8, chroma_product: u32, x_factor_255: u16) -> u8 {
    let value = value as u32;
    let x_factor = x_factor_255 as u32;
    ((value * 65_025 - chroma_product * 255 + chroma_product * x_factor + 32_512) / 65_025).min(255)
        as u8
}

fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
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

struct RgbToXyzTables {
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

pub(super) struct RgbToXyzRgTables {
    rg: Box<[Xyz; 256 * 256]>,
    x_b: [f32; 256],
    y_b: [f32; 256],
    z_b: [f32; 256],
}

#[derive(Clone, Copy)]
struct Xyz {
    x: f32,
    y: f32,
    z: f32,
}

fn rgb_to_xyz_tables() -> &'static RgbToXyzTables {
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
        for value in 0..256 {
            let linear = srgb[value];
            tables.x_r[value] = 0.412_456_4 * linear / 0.950_47;
            tables.x_g[value] = 0.357_576_1 * linear / 0.950_47;
            tables.x_b[value] = 0.180_437_5 * linear / 0.950_47;
            tables.y_r[value] = 0.212_672_9 * linear;
            tables.y_g[value] = 0.715_152_2 * linear;
            tables.y_b[value] = 0.072_175 * linear;
            tables.z_r[value] = 0.019_333_9 * linear / 1.088_83;
            tables.z_g[value] = 0.119_192 * linear / 1.088_83;
            tables.z_b[value] = 0.950_304_1 * linear / 1.088_83;
        }
        tables
    })
}

pub(super) fn rgb_to_xyz_rg_tables() -> &'static RgbToXyzRgTables {
    static TABLES: OnceLock<RgbToXyzRgTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let xyz = rgb_to_xyz_tables();
        let mut rg = Box::new(
            [Xyz {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }; 256 * 256],
        );
        for r in 0..256 {
            let row = r * 256;
            for g in 0..256 {
                let index = row + g;
                rg[index] = Xyz {
                    x: xyz.x_r[r] + xyz.x_g[g],
                    y: xyz.y_r[r] + xyz.y_g[g],
                    z: xyz.z_r[r] + xyz.z_g[g],
                };
            }
        }
        RgbToXyzRgTables {
            rg,
            x_b: xyz.x_b,
            y_b: xyz.y_b,
            z_b: xyz.z_b,
        }
    })
}

#[derive(Clone, Copy)]
pub(super) struct LinearRgb {
    r: f32,
    g: f32,
    b: f32,
}

pub(super) struct EncodedLabTables {
    xy: Box<[LinearRgb; 256 * 256]>,
    z: Box<[LinearRgb; 256 * 256]>,
}

pub(super) fn encoded_lab_tables() -> &'static EncodedLabTables {
    static TABLES: OnceLock<EncodedLabTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut xy = Box::new(
            [LinearRgb {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            }; 256 * 256],
        );
        let mut z = Box::new(
            [LinearRgb {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            }; 256 * 256],
        );
        for l in 0..256 {
            let fy = (l as f32 * 100.0 / 255.0 + 16.0) / 116.0;
            let y = lab_f_inv(fy);
            for a in 0..256 {
                let x = 0.950_47 * lab_f_inv(fy + (a as f32 - 128.0) / 500.0);
                xy[l * 256 + a] = LinearRgb {
                    r: 3.240_454_2 * x - 1.537_138_5 * y,
                    g: -0.969_266 * x + 1.876_010_8 * y,
                    b: 0.055_643_4 * x - 0.204_025_9 * y,
                };
            }
            for b in 0..256 {
                let z_value = 1.088_83 * lab_f_inv(fy - (b as f32 - 128.0) / 200.0);
                z[l * 256 + b] = LinearRgb {
                    r: -0.498_531_4 * z_value,
                    g: 0.041_556 * z_value,
                    b: 1.057_225_2 * z_value,
                };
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

#[inline]
fn unit_lookup_index(value: f32) -> usize {
    if value <= 0.0 {
        0
    } else if value >= 1.0 {
        UNIT_LOOKUP_LEN - 1
    } else {
        (value.mul_add(UNIT_LOOKUP_MAX_INDEX, 0.5)) as usize
    }
}

#[inline]
fn round_to_u8(value: f32) -> u8 {
    if value <= 0.0 {
        0
    } else if value >= 255.0 {
        255
    } else {
        (value + 0.5) as u8
    }
}

pub(super) fn lab_f_unit_table() -> &'static Box<[f32; UNIT_LOOKUP_LEN]> {
    static TABLE: OnceLock<Box<[f32; UNIT_LOOKUP_LEN]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0.0; UNIT_LOOKUP_LEN]);
        for (index, value) in table.iter_mut().enumerate() {
            *value = lab_f(index as f32 / UNIT_LOOKUP_MAX_INDEX);
        }
        table
    })
}

pub(super) fn linear_to_srgb_unit_table() -> &'static Box<[u8; UNIT_LOOKUP_LEN]> {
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
