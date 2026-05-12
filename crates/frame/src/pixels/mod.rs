use crate::PackedChannels;
use eidos_core::{PixelValue, Rgb8, Rgba8};

pub fn read_rgb8(pixel: &[u8], channels: PackedChannels) -> Rgb8 {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => Rgb8 {
            r: pixel[0],
            g: pixel[1],
            b: pixel[2],
        },
        PackedChannels::Bgr | PackedChannels::Bgra => Rgb8 {
            r: pixel[2],
            g: pixel[1],
            b: pixel[0],
        },
    }
}

pub fn read_rgba8(pixel: &[u8], channels: PackedChannels) -> Rgba8 {
    let rgb = read_rgb8(pixel, channels);
    Rgba8 {
        r: rgb.r,
        g: rgb.g,
        b: rgb.b,
        a: match channels {
            PackedChannels::Rgb | PackedChannels::Bgr => 255,
            PackedChannels::Rgba | PackedChannels::Bgra => pixel[3],
        },
    }
}

pub fn read_pixel_value(pixel: &[u8], channels: PackedChannels) -> PixelValue {
    let rgba = read_rgba8(pixel, channels);
    match channels {
        PackedChannels::Rgb | PackedChannels::Bgr => PixelValue::rgb(rgba.r, rgba.g, rgba.b),
        PackedChannels::Rgba | PackedChannels::Bgra => {
            PixelValue::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
        }
    }
}

pub fn write_rgb8(pixel: &mut [u8], channels: PackedChannels, rgb: Rgb8) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            pixel[0] = rgb.r;
            pixel[1] = rgb.g;
            pixel[2] = rgb.b;
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            pixel[0] = rgb.b;
            pixel[1] = rgb.g;
            pixel[2] = rgb.r;
        }
    }
}

pub fn write_rgba8(pixel: &mut [u8], channels: PackedChannels, rgba: Rgba8) {
    write_rgb8(
        pixel,
        channels,
        Rgb8 {
            r: rgba.r,
            g: rgba.g,
            b: rgba.b,
        },
    );
    if matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        pixel[3] = rgba.a;
    }
}

pub fn write_pixel_value(pixel: &mut [u8], channels: PackedChannels, value: PixelValue) {
    write_rgb8(
        pixel,
        channels,
        Rgb8 {
            r: value.r,
            g: value.g,
            b: value.b,
        },
    );
    if let (Some(alpha), PackedChannels::Rgba | PackedChannels::Bgra) = (value.a, channels) {
        pixel[3] = alpha;
    }
}

pub fn rgb8_luma(rgb: Rgb8) -> u8 {
    ((77u16 * rgb.r as u16 + 150u16 * rgb.g as u16 + 29u16 * rgb.b as u16) >> 8) as u8
}

pub fn packed_luma(pixel: &[u8], channels: PackedChannels) -> u8 {
    rgb8_luma(read_rgb8(pixel, channels))
}

pub fn yuv_to_rgb8(y: u8, u: u8, v: u8) -> Rgb8 {
    let c = (y as i32).saturating_sub(16).max(0);
    let d = u as i32 - 128;
    let e = v as i32 - 128;
    Rgb8 {
        r: clamp_yuv_channel((298 * c + 409 * e + 128) >> 8),
        g: clamp_yuv_channel((298 * c - 100 * d - 208 * e + 128) >> 8),
        b: clamp_yuv_channel((298 * c + 516 * d + 128) >> 8),
    }
}

fn clamp_yuv_channel(value: i32) -> u8 {
    value.clamp(0, 255) as u8
}
