use crate::{BlendMode, Rgba8};
use eidos_core::{EidosError, EidosResult};
use eidos_frame::{PackedChannels, fill_rgba8_row, read_rgba8, write_rgba8};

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
        (PackedChannels::Rgb, BlendMode::SourceOver) => {
            write_source_over_span_layout::<3, 0, 1, 2>(span, width, color)
        }
        (PackedChannels::Bgr, BlendMode::SourceOver) => {
            write_source_over_span_layout::<3, 2, 1, 0>(span, width, color)
        }
        (PackedChannels::Rgba, BlendMode::SourceOver) => {
            write_source_over_span_layout::<4, 0, 1, 2>(span, width, color)
        }
        (PackedChannels::Bgra, BlendMode::SourceOver) => {
            write_source_over_span_layout::<4, 2, 1, 0>(span, width, color)
        }
        (PackedChannels::Rgb, BlendMode::Additive) => {
            write_additive_span_layout::<3, 0, 1, 2>(span, width, color)
        }
        (PackedChannels::Bgr, BlendMode::Additive) => {
            write_additive_span_layout::<3, 2, 1, 0>(span, width, color)
        }
        (PackedChannels::Rgba, BlendMode::Additive) => {
            write_additive_span_layout::<4, 0, 1, 2>(span, width, color)
        }
        (PackedChannels::Bgra, BlendMode::Additive) => {
            write_additive_span_layout::<4, 2, 1, 0>(span, width, color)
        }
    }
}

fn write_source_over_span_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    span: &mut [u8],
    width: usize,
    color: Rgba8,
) {
    if color.a == 255 {
        fill_span_layout::<BPP, R, G, B>(span, width, color);
        return;
    }
    let alpha = color.a as u16;
    let inv = 255u16.saturating_sub(alpha);
    for pixel in span.chunks_exact_mut(BPP).take(width) {
        pixel[R] = (((color.r as u16 * alpha) + (pixel[R] as u16 * inv) + 127) / 255) as u8;
        pixel[G] = (((color.g as u16 * alpha) + (pixel[G] as u16 * inv) + 127) / 255) as u8;
        pixel[B] = (((color.b as u16 * alpha) + (pixel[B] as u16 * inv) + 127) / 255) as u8;
        if BPP == 4 {
            pixel[3] = 255;
        }
    }
}

fn write_additive_span_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    span: &mut [u8],
    width: usize,
    color: Rgba8,
) {
    let alpha = color.a as u16;
    let add_r = ((color.r as u16 * alpha + 127) / 255) as u8;
    let add_g = ((color.g as u16 * alpha + 127) / 255) as u8;
    let add_b = ((color.b as u16 * alpha + 127) / 255) as u8;
    for pixel in span.chunks_exact_mut(BPP).take(width) {
        pixel[R] = pixel[R].saturating_add(add_r);
        pixel[G] = pixel[G].saturating_add(add_g);
        pixel[B] = pixel[B].saturating_add(add_b);
        if BPP == 4 {
            pixel[3] = 255;
        }
    }
}

fn fill_span_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    span: &mut [u8],
    width: usize,
    color: Rgba8,
) {
    for pixel in span.chunks_exact_mut(BPP).take(width) {
        pixel[R] = color.r;
        pixel[G] = color.g;
        pixel[B] = color.b;
        if BPP == 4 {
            pixel[3] = color.a;
        }
    }
}

pub(crate) fn write_masked_pixel_row(
    row: &mut [u8],
    mask: &[u8],
    channels: PackedChannels,
    width: usize,
    color: Rgba8,
    blend: BlendMode,
) -> EidosResult<()> {
    if color.a == 0 && matches!(blend, BlendMode::SourceOver | BlendMode::Additive) {
        return Ok(());
    }
    match (channels, blend) {
        (PackedChannels::Rgb, BlendMode::Replace) => {
            write_masked_replace_row_layout::<3, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgr, BlendMode::Replace) => {
            write_masked_replace_row_layout::<3, 2, 1, 0>(row, mask, width, color)
        }
        (PackedChannels::Rgba, BlendMode::Replace) => {
            write_masked_replace_row_layout::<4, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgra, BlendMode::Replace) => {
            write_masked_replace_row_layout::<4, 2, 1, 0>(row, mask, width, color)
        }
        (PackedChannels::Rgb, BlendMode::SourceOver) => {
            write_masked_source_over_row_layout::<3, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgr, BlendMode::SourceOver) => {
            write_masked_source_over_row_layout::<3, 2, 1, 0>(row, mask, width, color)
        }
        (PackedChannels::Rgba, BlendMode::SourceOver) => {
            write_masked_source_over_row_layout::<4, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgra, BlendMode::SourceOver) => {
            write_masked_source_over_row_layout::<4, 2, 1, 0>(row, mask, width, color)
        }
        (PackedChannels::Rgb, BlendMode::Additive) => {
            write_masked_additive_row_layout::<3, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgr, BlendMode::Additive) => {
            write_masked_additive_row_layout::<3, 2, 1, 0>(row, mask, width, color)
        }
        (PackedChannels::Rgba, BlendMode::Additive) => {
            write_masked_additive_row_layout::<4, 0, 1, 2>(row, mask, width, color)
        }
        (PackedChannels::Bgra, BlendMode::Additive) => {
            write_masked_additive_row_layout::<4, 2, 1, 0>(row, mask, width, color)
        }
    }
}

fn write_masked_replace_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    row: &mut [u8],
    mask: &[u8],
    width: usize,
    color: Rgba8,
) -> EidosResult<()> {
    validate_masked_row::<BPP>(row, mask, width)?;
    for (start, end) in MaskRuns::new(mask, width) {
        for x in start..end {
            let offset = x * BPP;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            if BPP == 4 {
                row[offset + 3] = color.a;
            }
        }
    }
    Ok(())
}

fn write_masked_source_over_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    row: &mut [u8],
    mask: &[u8],
    width: usize,
    color: Rgba8,
) -> EidosResult<()> {
    validate_masked_row::<BPP>(row, mask, width)?;
    if color.a == 255 {
        for (start, end) in MaskRuns::new(mask, width) {
            for x in start..end {
                let offset = x * BPP;
                row[offset + R] = color.r;
                row[offset + G] = color.g;
                row[offset + B] = color.b;
                if BPP == 4 {
                    row[offset + 3] = color.a;
                }
            }
        }
        return Ok(());
    }
    let alpha = color.a as u16;
    let inv = 255u16.saturating_sub(alpha);
    for (start, end) in MaskRuns::new(mask, width) {
        for x in start..end {
            let offset = x * BPP;
            row[offset + R] =
                (((color.r as u16 * alpha) + (row[offset + R] as u16 * inv) + 127) / 255) as u8;
            row[offset + G] =
                (((color.g as u16 * alpha) + (row[offset + G] as u16 * inv) + 127) / 255) as u8;
            row[offset + B] =
                (((color.b as u16 * alpha) + (row[offset + B] as u16 * inv) + 127) / 255) as u8;
            if BPP == 4 {
                row[offset + 3] = 255;
            }
        }
    }
    Ok(())
}

fn write_masked_additive_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    row: &mut [u8],
    mask: &[u8],
    width: usize,
    color: Rgba8,
) -> EidosResult<()> {
    validate_masked_row::<BPP>(row, mask, width)?;
    let alpha = color.a as u16;
    let add_r = ((color.r as u16 * alpha + 127) / 255) as u8;
    let add_g = ((color.g as u16 * alpha + 127) / 255) as u8;
    let add_b = ((color.b as u16 * alpha + 127) / 255) as u8;
    for (start, end) in MaskRuns::new(mask, width) {
        for x in start..end {
            let offset = x * BPP;
            row[offset + R] = row[offset + R].saturating_add(add_r);
            row[offset + G] = row[offset + G].saturating_add(add_g);
            row[offset + B] = row[offset + B].saturating_add(add_b);
            if BPP == 4 {
                row[offset + 3] = 255;
            }
        }
    }
    Ok(())
}

struct MaskRuns<'a> {
    mask: &'a [u8],
    width: usize,
    x: usize,
}

impl<'a> MaskRuns<'a> {
    fn new(mask: &'a [u8], width: usize) -> Self {
        Self { mask, width, x: 0 }
    }
}

impl Iterator for MaskRuns<'_> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        while self.x < self.width && self.mask[self.x] == 0 {
            self.x += 1;
        }
        if self.x == self.width {
            return None;
        }
        let start = self.x;
        while self.x < self.width && self.mask[self.x] != 0 {
            self.x += 1;
        }
        Some((start, self.x))
    }
}

fn validate_masked_row<const BPP: usize>(row: &[u8], mask: &[u8], width: usize) -> EidosResult<()> {
    let byte_len = width
        .checked_mul(BPP)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "masked draw row byte count overflowed",
        })?;
    if mask.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "masked draw mask row is shorter than visible width",
        });
    }
    if row.len() < byte_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "masked draw destination row is shorter than visible width",
        });
    }
    Ok(())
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
