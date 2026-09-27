use crate::{BlendMode, EidosResult, Rgba8};
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvPathKind, CvRun, EidosError, FrameLease,
    VisibleRowMut, VisibleRowsMut,
};
use eidos_frame::{
    FrameFormatClass, PackedChannels, additive_rgba_packed_row, fill_rgba8_row_with_backend,
    read_rgba8, source_over_rgba_packed_row_with_backend, validate_writable, write_rgba8,
};

/// Pixels one draw call wrote, split by the backend that wrote them.
///
/// Rule: a call reports the backend that wrote the most pixels; ties,
/// including calls that wrote nothing, report `ScalarSpecialized`. A row a
/// vector kernel wrote counts entirely as vector, including the short scalar
/// tail the kernel leaves.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BackendTally {
    scalar_pixels: u64,
    vector_pixels: u64,
    vector_backend: Option<CvBackendKind>,
}

impl BackendTally {
    pub(crate) fn record(&mut self, backend: CvBackendKind, pixels: u64) {
        match backend {
            CvBackendKind::Unknown | CvBackendKind::Scalar | CvBackendKind::ScalarSpecialized => {
                self.scalar_pixels = self.scalar_pixels.saturating_add(pixels);
            }
            vector => {
                self.vector_pixels = self.vector_pixels.saturating_add(pixels);
                self.vector_backend = Some(vector);
            }
        }
    }

    pub(crate) fn merge(&mut self, other: Self) {
        self.scalar_pixels = self.scalar_pixels.saturating_add(other.scalar_pixels);
        self.vector_pixels = self.vector_pixels.saturating_add(other.vector_pixels);
        if other.vector_backend.is_some() {
            self.vector_backend = other.vector_backend;
        }
    }

    pub(crate) fn backend(&self) -> CvBackendKind {
        match self.vector_backend {
            Some(vector) if self.vector_pixels > self.scalar_pixels => vector,
            _ => CvBackendKind::ScalarSpecialized,
        }
    }

    pub(crate) fn pixels(&self) -> u64 {
        self.scalar_pixels.saturating_add(self.vector_pixels)
    }

    /// The record of a call that wrote these pixels in place at
    /// `bytes_per_pixel`.
    pub(crate) fn run(&self, bytes_per_pixel: usize) -> CvRun {
        let pixels = self.pixels();
        CvRun::new(CvPathKind::Native, self.backend())
            .with_pixels(pixels, pixels)
            .with_io_bytes(0, pixels.saturating_mul(bytes_per_pixel as u64))
    }
}

/// Destination rows of one draw call, with the tally of what wrote them.
pub(crate) struct DrawRows<'a> {
    rows: VisibleRowsMut<'a>,
    tally: BackendTally,
}

impl<'a> DrawRows<'a> {
    pub(crate) fn new(rows: VisibleRowsMut<'a>) -> Self {
        Self {
            rows,
            tally: BackendTally::default(),
        }
    }

    pub(crate) fn for_each_row_mut<F>(&mut self, f: F)
    where
        F: FnMut(usize, VisibleRowMut<'_>),
    {
        self.rows.for_each_row_mut(f);
    }

    pub(crate) fn record(&mut self, backend: CvBackendKind, pixels: u64) {
        self.tally.record(backend, pixels);
    }

    pub(crate) fn merge(&mut self, tally: BackendTally) {
        self.tally.merge(tally);
    }

    pub(crate) fn tally(&self) -> BackendTally {
        self.tally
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
/// of the primitive work it performed by the [`BackendTally`] rule.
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
            let (value, tally, bpp) = match validate_writable(frame)?.format_class() {
                FrameFormatClass::PackedColor(channels) => {
                    let mut rows = DrawRows::new(frame.visible_rows_mut(0)?);
                    let value = draw(DrawTarget::Packed(&mut rows, channels, width, height))?;
                    (value, rows.tally(), channels.bytes_per_pixel())
                }
                FrameFormatClass::Luma8 => {
                    let mut rows = DrawRows::new(frame.visible_rows_mut(0)?);
                    let value = draw(DrawTarget::Luma(&mut rows, width, height))?;
                    (value, rows.tally(), 1)
                }
                _ => {
                    return Err(EidosError::UnsupportedFormat {
                        fourcc: descriptor.fourcc,
                    });
                }
            };
            Ok((value, tally.run(bpp)))
        },
    )
}

/// Writes one span and returns the backend that wrote it.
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
    match blend {
        BlendMode::Replace => fill_rgba8_row_with_backend(channels, width, span, color),
        BlendMode::SourceOver => {
            source_over_rgba_packed_row_with_backend(channels, width, span, color)
        }
        BlendMode::Additive => {
            // eidos-frame has no vector kernel for a constant-color additive span.
            additive_rgba_packed_row(channels, width, span, color);
            CvBackendKind::ScalarSpecialized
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
