use crate::{BlendMode, EidosResult, Rgba8};
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvPathKind, CvRun, EidosError, FrameLease,
    VisibleRowMut, VisibleRowsMut,
};
use eidos_frame::backend_tally::TallySummary;
use eidos_frame::{
    FrameFormatClass, PackedChannels, additive_rgba_packed_row, fill_rgba8_row_with_backend,
    read_rgba8, source_over_rgba_packed_row_with_backend, validate_writable, write_rgba8,
};

mod colorize;
mod vector;
pub(crate) use colorize::{Colorize, heat_map_row, label_map_row};
pub(crate) use vector::{
    ColorBlend, PixelPattern, dispatched_backend, masked_pattern_row, pattern_span,
    saturating_add_row,
};

/// The record of a draw call that wrote `summary.pixels` pixels in place at
/// `bytes_per_pixel`.
///
/// A call reports the backend that wrote the most pixels
/// ([`eidos_frame::backend_tally`]); calls that wrote nothing report
/// `ScalarSpecialized`. A span a vector kernel wrote counts entirely as
/// vector, including the short scalar tail the kernel leaves.
pub(crate) fn draw_run(summary: TallySummary, bytes_per_pixel: usize) -> CvRun {
    CvRun::new(CvPathKind::Native, summary.backend)
        .with_pixels(summary.pixels, summary.pixels)
        .with_io_bytes(0, summary.pixels.saturating_mul(bytes_per_pixel as u64))
}

/// Runs `row(y, visible_row)` over every row of plane 0 and returns the
/// executor that ran. Under an automatic policy the rows go to the shared
/// executor only when it picks Rayon for `hint`; otherwise they run in a
/// frame loop here: through the executor's serial loop, frame-overlay rows
/// measured 1.1-1.2x slower.
#[inline(always)]
pub(crate) fn for_each_draw_row<F>(
    frame: &mut FrameLease,
    policy: eidos_frame::row_execution::RowExecutionPolicy,
    hint: eidos_frame::row_execution::RowExecutionWorkHint,
    row: F,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    use eidos_frame::row_execution::{
        ExecutionSummary, RowExecutionPolicy, auto_prefers_rayon_with_hint,
        for_each_visible_row_mut_with_policy_and_hint,
    };
    let shape = frame.plane_shape(0)?;
    if policy == RowExecutionPolicy::Auto
        && auto_prefers_rayon_with_hint(
            shape.height,
            shape.row_bytes.saturating_mul(shape.height),
            hint,
        )
    {
        return for_each_visible_row_mut_with_policy_and_hint(
            frame,
            0,
            RowExecutionPolicy::Rayon,
            hint,
            row,
        )
        .map(ExecutionSummary::from);
    }
    let mut result = Ok(());
    frame
        .visible_rows_mut(0)?
        .for_each_row_mut(|y, mut visible| {
            if result.is_ok() {
                result = row(y, visible.data());
            }
        });
    result.map(|()| ExecutionSummary::serial())
}

/// Destination rows of one draw call. Writes are noted in the enclosing
/// [`eidos_frame::backend_tally`].
pub(crate) struct DrawRows<'a> {
    rows: VisibleRowsMut<'a>,
}

impl<'a> DrawRows<'a> {
    pub(crate) fn new(rows: VisibleRowsMut<'a>) -> Self {
        Self { rows }
    }

    pub(crate) fn for_each_row_mut<F>(&mut self, f: F)
    where
        F: FnMut(usize, VisibleRowMut<'_>),
    {
        self.rows.for_each_row_mut(f);
    }

    pub(crate) fn record(&mut self, backend: CvBackendKind, pixels: u64) {
        eidos_frame::backend_tally::note(backend, pixels as usize);
    }
}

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

/// The destination of one draw call: packed color rows with their layout,
/// or 8-bit luma rows, each with the frame width and height.
pub(crate) enum DrawTarget<'rows, 'frame> {
    Packed(&'rows mut DrawRows<'frame>, PackedChannels, i32, i32),
    Luma(&'rows mut DrawRows<'frame>, i32, i32),
}

/// Runs one draw call on `frame` under `metrics`, reporting the backend
/// that wrote most of its pixels.
pub(crate) fn measure_draw<T>(
    metrics: &mut CvMetricsState,
    frame: &mut FrameLease,
    draw: impl FnOnce(DrawTarget<'_, '_>) -> EidosResult<T>,
) -> EidosResult<T> {
    let descriptor = frame.descriptor();
    metrics.measure(
        descriptor.fourcc,
        descriptor.fourcc,
        CvDimensions::from(&descriptor),
        || {
            let width = descriptor.width as i32;
            let height = descriptor.height as i32;
            let format = validate_writable(frame)?.format_class();
            let (value, summary) =
                eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
                    match format {
                        FrameFormatClass::PackedColor(channels) => {
                            let mut rows = DrawRows::new(frame.visible_rows_mut(0)?);
                            let value =
                                draw(DrawTarget::Packed(&mut rows, channels, width, height))?;
                            Ok((value, channels.bytes_per_pixel()))
                        }
                        FrameFormatClass::Luma8 => {
                            let mut rows = DrawRows::new(frame.visible_rows_mut(0)?);
                            let value = draw(DrawTarget::Luma(&mut rows, width, height))?;
                            Ok((value, 1))
                        }
                        _ => Err(EidosError::UnsupportedFormat {
                            fourcc: descriptor.fourcc,
                        }),
                    }
                });
            let (value, bpp) = value?;
            Ok((value, draw_run(summary, bpp)))
        },
    )
}

/// Spans and rows narrower than this stay on the scalar kernels: dispatch
/// and pattern setup cost more than the vector blend saves.
pub(crate) const MIN_VECTOR_SPAN: usize = 32;
/// Three-byte fills are plain byte copies; the vector fill wins from here.
const MIN_VECTOR_FILL3: usize = 64;

/// Writes one span and returns the backend that wrote it.
///
/// Four-byte fills keep the eidos-frame pattern store, which measured faster
/// than the vector-layer fill on every backend.
pub(crate) fn write_span(
    row: &mut [u8],
    channels: PackedChannels,
    span: DrawSpan,
    color: Rgba8,
    blend: BlendMode,
) -> CvBackendKind {
    let bpp = channels.bytes_per_pixel();
    let width = span.width;
    let start = span.start_x.saturating_mul(bpp);
    let Some(span) = row.get_mut(start..start.saturating_add(width.saturating_mul(bpp))) else {
        return CvBackendKind::ScalarSpecialized;
    };
    let blend = match blend {
        // Transparent source-over and additive colors leave the span as is;
        // an opaque source-over color is a fill.
        BlendMode::SourceOver | BlendMode::Additive if color.a == 0 => {
            return CvBackendKind::ScalarSpecialized;
        }
        BlendMode::Replace => ColorBlend::Replace,
        BlendMode::SourceOver if color.a == u8::MAX => ColorBlend::Replace,
        BlendMode::SourceOver => ColorBlend::SourceOver,
        BlendMode::Additive => ColorBlend::Additive,
    };
    match blend {
        ColorBlend::Replace if bpp == 4 || width < MIN_VECTOR_FILL3 => {
            fill_rgba8_row_with_backend(channels, width, span, color)
        }
        ColorBlend::SourceOver if width < MIN_VECTOR_SPAN => {
            source_over_rgba_packed_row_with_backend(channels, width, span, color)
        }
        ColorBlend::Additive if width < MIN_VECTOR_SPAN => {
            additive_rgba_packed_row(channels, width, span, color);
            CvBackendKind::ScalarSpecialized
        }
        blend => pattern_span(PixelPattern::new(channels, color, blend), width, span),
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
