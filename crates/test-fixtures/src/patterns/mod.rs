use crate::{FixturePattern, FixtureSize};
use eidos_core::FrameLease;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::FrameFormatClass;
use eidos_geometry::{PointI, RectI};

use crate::markers::known_marker_value;

pub(crate) fn fill_first_plane(
    frame: &mut FrameLease,
    size: FixtureSize,
    format_class: FrameFormatClass,
    row_bytes: usize,
    pattern: FixturePattern,
) {
    let Some(mut planes) = frame.write() else {
        return;
    };
    let Some(plane) = planes.plane(0) else {
        return;
    };
    let stride = plane.stride;
    let data = plane.data;
    for y in 0..size.height as usize {
        let row_start = y * stride;
        let visible_end = row_start.saturating_add(row_bytes).min(data.len());
        let padding_end = row_start.saturating_add(stride).min(data.len());
        fill_visible_row(&mut data[row_start..visible_end], format_class, pattern, y);
        for byte in &mut data[visible_end..padding_end] {
            *byte = 0xA5;
        }
    }
}

/// Fills the first plane's bytes from `start` on (past its `stride *
/// height` rows) with `value`.
pub(crate) fn fill_after_rows(frame: &mut FrameLease, start: usize, value: u8) {
    let Some(mut planes) = frame.write() else {
        return;
    };
    if let Some(plane) = planes.plane(0)
        && let Some(tail) = plane.data.get_mut(start..)
    {
        tail.fill(value);
    }
}

fn fill_visible_row(
    row: &mut [u8],
    format_class: FrameFormatClass,
    pattern: FixturePattern,
    y: usize,
) {
    match format_class {
        FrameFormatClass::HighBitDepth(kind) => match kind {
            eidos_frame::HighBitDepthKind::Luma16 => {
                for (x, pixel) in row.chunks_exact_mut(2).enumerate() {
                    let value = u16::from(pattern_value(pattern, x, y)) * 257;
                    pixel.copy_from_slice(&value.to_le_bytes());
                }
            }
            eidos_frame::HighBitDepthKind::DepthF32 => {
                for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
                    let value = f32::from(pattern_value(pattern, x, y)) / 255.0;
                    pixel.copy_from_slice(&value.to_le_bytes());
                }
            }
            eidos_frame::HighBitDepthKind::Rgb16 | eidos_frame::HighBitDepthKind::Bgr16 => {
                for (x, pixel) in row.chunks_exact_mut(6).enumerate() {
                    let value = u16::from(pattern_value(pattern, x, y)) * 257;
                    let bytes = value.to_le_bytes();
                    pixel[0..2].copy_from_slice(&bytes);
                    pixel[2..4].copy_from_slice(&bytes);
                    pixel[4..6].copy_from_slice(&bytes);
                }
            }
        },
        _ => fill_byte_row(row, pattern, y),
    }
}

/// One row of an 8-bit-per-sample plane: `pattern_value` for each byte, with
/// the patterns that do not depend on `x` (or only through a wrapping
/// product) hoisted out of the per-byte match, so the row is a fill or a
/// vectorisable loop. The bytes are the same.
fn fill_byte_row(row: &mut [u8], pattern: FixturePattern, y: usize) {
    match pattern {
        FixturePattern::Zero => row.fill(0),
        FixturePattern::Solid(value) => row.fill(value),
        FixturePattern::SubpixelGradient {
            origin,
            x_step,
            y_step,
        } => {
            let base = origin.wrapping_add((y as u8).wrapping_mul(y_step));
            for (x, byte) in row.iter_mut().enumerate() {
                *byte = base.wrapping_add((x as u8).wrapping_mul(x_step));
            }
        }
        _ => {
            for (x, byte) in row.iter_mut().enumerate() {
                *byte = pattern_value(pattern, x, y);
            }
        }
    }
}

pub(crate) fn pattern_value(pattern: FixturePattern, x: usize, y: usize) -> u8 {
    match pattern {
        FixturePattern::Zero => 0,
        FixturePattern::Solid(value) => value,
        FixturePattern::HorizontalGradient => x as u8,
        FixturePattern::SubpixelGradient {
            origin,
            x_step,
            y_step,
        } => origin
            .wrapping_add((x as u8).wrapping_mul(x_step))
            .wrapping_add((y as u8).wrapping_mul(y_step)),
        FixturePattern::Checkerboard { tile, low, high } => {
            let tile = tile.max(1) as usize;
            if (x / tile + y / tile).is_multiple_of(2) {
                low
            } else {
                high
            }
        }
        FixturePattern::LowContrastCheckerboard { tile, base, delta } => {
            let tile = tile.max(1) as usize;
            if (x / tile + y / tile).is_multiple_of(2) {
                base.saturating_sub(delta)
            } else {
                base.saturating_add(delta)
            }
        }
        FixturePattern::DeterministicNoise { seed, low, high } => {
            let span = u16::from(high.saturating_sub(low)) + 1;
            low.saturating_add((noise_u32(seed, x, y) % u32::from(span)) as u8)
        }
        FixturePattern::SingleRect {
            rect,
            value,
            background,
        } => {
            if rect_contains(rect, x, y) {
                value
            } else {
                background
            }
        }
        FixturePattern::Line {
            start,
            end,
            thickness,
            value,
            background,
        } => {
            if point_near_line(
                PointI {
                    x: x as i32,
                    y: y as i32,
                },
                start,
                end,
                thickness,
            ) {
                value
            } else {
                background
            }
        }
        FixturePattern::Circle {
            center,
            radius,
            value,
            background,
        } => {
            let dx = x as i32 - center.x;
            let dy = y as i32 - center.y;
            if dx.saturating_mul(dx) + dy.saturating_mul(dy) <= (radius * radius) as i32 {
                value
            } else {
                background
            }
        }
        FixturePattern::Polygon {
            points,
            value,
            background,
        } => {
            if point_in_polygon(
                points,
                PointI {
                    x: x as i32,
                    y: y as i32,
                },
            ) {
                value
            } else {
                background
            }
        }
        FixturePattern::BlurSpot {
            center,
            radius,
            high,
            low,
        } => {
            let dx = x as f32 - center.x;
            let dy = y as f32 - center.y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance >= radius.max(0.001) {
                low
            } else {
                let t = 1.0 - distance / radius.max(0.001);
                low.saturating_add(((high.saturating_sub(low) as f32) * t) as u8)
            }
        }
        FixturePattern::CalibrationGrid {
            rows,
            cols,
            spacing,
            dot_radius,
            foreground,
            background,
        } => {
            let mut hit = false;
            for gy in 0..rows {
                for gx in 0..cols {
                    let cx = (gx + 1) * spacing;
                    let cy = (gy + 1) * spacing;
                    let dx = x as i32 - cx as i32;
                    let dy = y as i32 - cy as i32;
                    hit |= dx.saturating_mul(dx) + dy.saturating_mul(dy)
                        <= (dot_radius * dot_radius) as i32;
                }
            }
            if hit { foreground } else { background }
        }
        FixturePattern::HoughLines { value, background } => {
            if x == y || x + y == 31 || y == 8 || x == 23 {
                value
            } else {
                background
            }
        }
        FixturePattern::MaskWithHole { outer, inner } => {
            if rect_contains(outer, x, y) && !rect_contains(inner, x, y) {
                255
            } else {
                0
            }
        }
        FixturePattern::KnownMarker(spec) => known_marker_value(spec, x, y),
    }
}

fn point_near_line(point: PointI, start: PointI, end: PointI, thickness: u32) -> bool {
    let px = point.x as f32;
    let py = point.y as f32;
    let sx = start.x as f32;
    let sy = start.y as f32;
    let ex = end.x as f32;
    let ey = end.y as f32;
    let vx = ex - sx;
    let vy = ey - sy;
    let wx = px - sx;
    let wy = py - sy;
    let len2 = vx * vx + vy * vy;
    let t = if len2 <= f32::EPSILON {
        0.0
    } else {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    };
    let cx = sx + t * vx;
    let cy = sy + t * vy;
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy <= (thickness.max(1) as f32 * 0.5).powi(2)
}

fn point_in_polygon(points: &[PointI], point: PointI) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let pi = points[i];
        let pj = points[j];
        let crosses = (pi.y > point.y) != (pj.y > point.y);
        if crosses {
            let x_intersection =
                (pj.x - pi.x) as f32 * (point.y - pi.y) as f32 / (pj.y - pi.y) as f32 + pi.x as f32;
            if (point.x as f32) < x_intersection {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

fn noise_u32(seed: u32, x: usize, y: usize) -> u32 {
    let mut value = seed ^ (x as u32).wrapping_mul(0x45d9f3b) ^ (y as u32).wrapping_mul(0x119de1f3);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846ca68b);
    value ^ (value >> 16)
}

fn rect_contains(rect: RectI, x: usize, y: usize) -> bool {
    let x = x as i32;
    let y = y as i32;
    x >= rect.x
        && y >= rect.y
        && x < rect.x.saturating_add(rect.width as i32)
        && y < rect.y.saturating_add(rect.height as i32)
}
