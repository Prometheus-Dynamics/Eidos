use crate::{BlendMode, Rgba8};
use eidos_core::EidosError;
use eidos_frame::{
    PackedChannels, additive_rgba_packed_row, fill_rgba8_row, read_rgba8,
    source_over_rgba_packed_row, write_rgba8,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DrawSpan {
    pub(crate) y: usize,
    pub(crate) start_x: usize,
    pub(crate) width: usize,
}

impl DrawSpan {
    pub(crate) fn horizontal_clipped(
        y: i32,
        x0: i32,
        x1: i32,
        frame_width: i32,
        frame_height: i32,
    ) -> Option<Self> {
        if y < 0 || y >= frame_height || frame_width <= 0 {
            return None;
        }
        let left = x0.min(x1).max(0);
        let right = x0.max(x1).min(frame_width.saturating_sub(1));
        if left > right {
            return None;
        }
        Some(Self {
            y: y as usize,
            start_x: left as usize,
            width: right.saturating_sub(left).saturating_add(1) as usize,
        })
    }

    pub(crate) fn end_byte(self, channels: PackedChannels) -> Result<usize, EidosError> {
        let bpp = channels.bytes_per_pixel();
        self.start_x
            .checked_add(self.width)
            .and_then(|x| x.checked_mul(bpp))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "draw span byte offset overflowed",
            })
    }
}

pub(crate) fn write_pixel(
    pixel: &mut [u8],
    channels: PackedChannels,
    color: Rgba8,
    blend: BlendMode,
) {
    let color = match blend {
        BlendMode::Replace => color,
        BlendMode::SourceOver => blend_source_over(read_pixel(pixel, channels), color),
        BlendMode::Additive => blend_additive(read_pixel(pixel, channels), color),
    };
    write_rgba8(pixel, channels, color);
}

pub(crate) fn read_pixel(pixel: &[u8], channels: PackedChannels) -> Rgba8 {
    read_rgba8(pixel, channels)
}

pub(crate) fn write_span(
    row: &mut [u8],
    channels: PackedChannels,
    span: DrawSpan,
    color: Rgba8,
    blend: BlendMode,
) {
    write_pixel_span(row, channels, span.start_x, span.width, color, blend);
}

pub(crate) fn write_pixel_span(
    row: &mut [u8],
    channels: PackedChannels,
    start_x: usize,
    width: usize,
    color: Rgba8,
    blend: BlendMode,
) {
    let bpp = channels.bytes_per_pixel();
    let start = start_x.saturating_mul(bpp);
    let Some(span) = row.get_mut(start..start.saturating_add(width.saturating_mul(bpp))) else {
        return;
    };
    match (channels, blend) {
        (_, BlendMode::Replace) => fill_rgba8_row(channels, width, span, color),
        (_, BlendMode::SourceOver) => {
            source_over_rgba_packed_row(channels, width, span, color);
        }
        (_, BlendMode::Additive) => {
            additive_rgba_packed_row(channels, width, span, color);
        }
    }
}

fn blend_source_over(dst: Rgba8, src: Rgba8) -> Rgba8 {
    let alpha = src.a as u16;
    let inv = 255u16.saturating_sub(alpha);
    Rgba8 {
        r: (((src.r as u16 * alpha) + (dst.r as u16 * inv) + 127) / 255) as u8,
        g: (((src.g as u16 * alpha) + (dst.g as u16 * inv) + 127) / 255) as u8,
        b: (((src.b as u16 * alpha) + (dst.b as u16 * inv) + 127) / 255) as u8,
        a: 255,
    }
}

fn blend_additive(dst: Rgba8, src: Rgba8) -> Rgba8 {
    let alpha = src.a as u16;
    Rgba8 {
        r: dst
            .r
            .saturating_add(((src.r as u16 * alpha + 127) / 255) as u8),
        g: dst
            .g
            .saturating_add(((src.g as u16 * alpha + 127) / 255) as u8),
        b: dst
            .b
            .saturating_add(((src.b as u16 * alpha + 127) / 255) as u8),
        a: 255,
    }
}

pub(crate) fn write_luma_pixel(pixel: &mut u8, color: Rgba8, blend: BlendMode) {
    let src = rgba_luma(color);
    *pixel = match blend {
        BlendMode::Replace | BlendMode::SourceOver => {
            let alpha = color.a as u16;
            let inv = 255u16.saturating_sub(alpha);
            (((src as u16 * alpha) + (*pixel as u16 * inv) + 127) / 255) as u8
        }
        BlendMode::Additive => {
            pixel.saturating_add(((src as u16 * color.a as u16 + 127) / 255) as u8)
        }
    };
}

fn rgba_luma(color: Rgba8) -> u8 {
    ((color.r as u16 * 77 + color.g as u16 * 150 + color.b as u16 * 29 + 128) >> 8) as u8
}
