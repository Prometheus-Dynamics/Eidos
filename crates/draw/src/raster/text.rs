//! Zero-dependency built-in 5x7 ASCII bitmap text rasterizer for both packed
//! color and 8-bit luma frames (matching [`crate::TextRasterStrategy::BuiltInBitmap5x7`]).
//!
//! Uses only stack operations (zero heap allocations) and silently clips
//! out-of-bounds pixels so tag IDs and corner indices near frame borders never
//! fail or allocate.

use crate::pixels::{DrawRows, DrawSpan, write_pixel, write_span};
use crate::primitive::write_luma_pixel;
use crate::{BlendMode, DrawConfig, EidosResult, PointI, Rgba8};
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;

/// Returns 7 row bitmasks (bits 4..=0 from left to right) for an ASCII glyph.
fn glyph_5x7(ch: u8) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        b'0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        b'1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        b'2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        b'3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        b'4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        b'5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        b'6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        b'7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        b'8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        b'9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        b'#' => [
            0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
        ],
        b'-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        b'.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
        b':' => [
            0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000,
        ],
        b'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        b'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        b'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        b'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        b'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        b'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        b'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        b'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        _ => [0; 7],
    }
}

/// Formats an unsigned integer with an optional `#` prefix into a stack buffer.
pub(crate) fn format_id_stack(id: u32, with_hash: bool, buf: &mut [u8; 16]) -> &str {
    let mut digits = [0u8; 10];
    let mut count = 0usize;
    let mut n = id;
    loop {
        digits[count] = b'0' + (n % 10) as u8;
        count += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let mut pos = 0usize;
    if with_hash {
        buf[pos] = b'#';
        pos += 1;
    }
    for i in (0..count).rev() {
        buf[pos] = digits[i];
        pos += 1;
    }
    core::str::from_utf8(&buf[..pos]).unwrap_or("")
}

/// Draws ASCII `text` onto a packed color frame at top-left `origin`, with an
/// optional filled background pill (`bg`).
pub(crate) fn draw_text_packed(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    origin: PointI,
    text: &str,
    scale: u32,
    fg: Rgba8,
    bg: Option<Rgba8>,
    config: DrawConfig,
) -> EidosResult<()> {
    if text.is_empty() {
        return Ok(());
    }
    let scale = scale.max(1) as i32;
    let bytes = text.as_bytes();
    let text_w = (bytes.len() as i32) * 6 * scale - scale;
    let text_h = 7 * scale;

    let bpp = channels.bytes_per_pixel();
    if let Some(bg_color) = bg {
        let pad = scale.max(1);
        let x0 = (origin.x - pad).max(0);
        let y0 = (origin.y - pad).max(0);
        let x1 = (origin.x + text_w + pad - 1).min(width - 1);
        let y1 = (origin.y + text_h + pad - 1).min(height - 1);
        if x0 <= x1 && y0 <= y1 {
            let span_w = (x1 - x0 + 1) as usize;
            let start_x = x0 as usize;
            for y in y0..=y1 {
                if let Some(row) = rows.row_mut(y as usize) {
                    let span = DrawSpan {
                        y: y as usize,
                        start_x,
                        width: span_w,
                    };
                    let backend = write_span(row, channels, span, bg_color, config.blend);
                    rows.record(backend, span_w as u64);
                }
            }
        }
    }

    let mut written = 0u64;
    let mut cursor_x = origin.x;
    for &ch in bytes {
        let bitmap = glyph_5x7(ch);
        for (row_idx, &bits) in bitmap.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            let base_y = origin.y + (row_idx as i32) * scale;
            for dy in 0..scale {
                let py = base_y + dy;
                if py < 0 || py >= height {
                    continue;
                }
                let Some(row) = rows.row_mut(py as usize) else {
                    continue;
                };
                for col in 0..5 {
                    if (bits & (1 << (4 - col))) != 0 {
                        let base_x = cursor_x + col * scale;
                        for dx in 0..scale {
                            let px = base_x + dx;
                            if px < 0 || px >= width {
                                continue;
                            }
                            let start = (px as usize) * bpp;
                            if let Some(pixel) = row.get_mut(start..start + bpp) {
                                write_pixel(pixel, channels, fg, config.blend);
                                written += 1;
                            }
                        }
                    }
                }
            }
        }
        cursor_x += 6 * scale;
    }
    if written > 0 {
        rows.record(CvBackendKind::ScalarSpecialized, written);
    }
    Ok(())
}

/// Draws ASCII `text` onto an 8-bit luma frame at top-left `origin`, with an
/// optional filled background pill (`bg`).
pub(crate) fn draw_text_luma(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    origin: PointI,
    text: &str,
    scale: u32,
    fg: Rgba8,
    bg: Option<Rgba8>,
    config: DrawConfig,
) -> EidosResult<()> {
    if text.is_empty() {
        return Ok(());
    }
    let scale = scale.max(1) as i32;
    let bytes = text.as_bytes();
    let text_w = (bytes.len() as i32) * 6 * scale - scale;
    let text_h = 7 * scale;
    let mut written = 0u64;

    if let Some(bg_color) = bg {
        let pad = scale.max(1);
        let x0 = (origin.x - pad).max(0);
        let y0 = (origin.y - pad).max(0);
        let x1 = (origin.x + text_w + pad - 1).min(width - 1);
        let y1 = (origin.y + text_h + pad - 1).min(height - 1);
        if x0 <= x1 && y0 <= y1 {
            let start = x0 as usize;
            let end = (x1 + 1) as usize;
            let replace_luma = (config.blend == BlendMode::Replace
                || (config.blend == BlendMode::SourceOver && bg_color.a == u8::MAX))
                .then(|| {
                    let mut p = 0u8;
                    write_luma_pixel(&mut p, bg_color, BlendMode::Replace);
                    p
                });
            for y in y0..=y1 {
                if let Some(row) = rows.row_mut(y as usize)
                    && let Some(span) = row.get_mut(start..end)
                {
                    if let Some(luma) = replace_luma {
                        span.fill(luma);
                    } else {
                        for pixel in span.iter_mut() {
                            write_luma_pixel(pixel, bg_color, config.blend);
                        }
                    }
                    written += span.len() as u64;
                }
            }
        }
    }

    let replace_fg = (config.blend == BlendMode::Replace
        || (config.blend == BlendMode::SourceOver && fg.a == u8::MAX))
        .then(|| {
            let mut p = 0u8;
            write_luma_pixel(&mut p, fg, BlendMode::Replace);
            p
        });
    let mut cursor_x = origin.x;
    for &ch in bytes {
        let bitmap = glyph_5x7(ch);
        for (row_idx, &bits) in bitmap.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            let base_y = origin.y + (row_idx as i32) * scale;
            for dy in 0..scale {
                let py = base_y + dy;
                if py < 0 || py >= height {
                    continue;
                }
                let Some(row) = rows.row_mut(py as usize) else {
                    continue;
                };
                for col in 0..5 {
                    if (bits & (1 << (4 - col))) != 0 {
                        let base_x = cursor_x + col * scale;
                        let x0 = base_x.max(0);
                        let x1 = (base_x + scale - 1).min(width - 1);
                        if x0 <= x1
                            && let Some(span) = row.get_mut(x0 as usize..=(x1 as usize))
                        {
                            if let Some(luma) = replace_fg {
                                span.fill(luma);
                            } else {
                                for pixel in span.iter_mut() {
                                    write_luma_pixel(pixel, fg, config.blend);
                                }
                            }
                            written += span.len() as u64;
                        }
                    }
                }
            }
        }
        cursor_x += 6 * scale;
    }
    if written > 0 {
        rows.record(CvBackendKind::ScalarSpecialized, written);
    }
    Ok(())
}
