//! PNG decode and encode (feature `png`), from bytes or any reader/writer.
//!
//! Decoding expands palettes, low-bit grey and `tRNS` transparency, then
//! gives `R8`, `R16`, `RGB3`, `RG48` or `RGBA`: grey with alpha becomes
//! `RGBA`, and 16-bit RGBA or grey-with-alpha images are cut to 8 bits, the
//! formats having no 16-bit alpha form. 16-bit samples land in the frame's
//! little-endian order.

use std::io::{Cursor, Read, Write};

use eidos_core::prelude::*;
use eidos_core::{EidosError, EidosResult, FourCc, FrameLease};
use eidos_frame::{FrameFormatClass, HighBitDepthKind, PackedChannels};
use png::{BitDepth, ColorType, Transformations};

/// Decodes one PNG image from `bytes` (timestamp 0).
pub fn decode_png(bytes: &[u8]) -> EidosResult<FrameLease> {
    decode_with(bytes, false).or_else(|err| match err {
        // 16-bit images with alpha have no frame format: read them cut to 8.
        DecodeError::Wide16WithAlpha => decode_with(bytes, true).map_err(DecodeError::into_eidos),
        other => Err(other.into_eidos()),
    })
}

/// Reads `reader` to its end and decodes it as one PNG image.
pub fn read_png<R: Read + ?Sized>(reader: &mut R) -> EidosResult<FrameLease> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    decode_png(&bytes)
}

enum DecodeError {
    Wide16WithAlpha,
    Png(png::DecodingError),
    Eidos(EidosError),
}

impl DecodeError {
    fn into_eidos(self) -> EidosError {
        match self {
            Self::Wide16WithAlpha => failed("decode_png", "16-bit image with alpha"),
            Self::Png(err) => failed("decode_png", &err.to_string()),
            Self::Eidos(err) => err,
        }
    }
}

fn decode_with(bytes: &[u8], strip_16: bool) -> Result<FrameLease, DecodeError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    let mut transformations = Transformations::EXPAND;
    if strip_16 {
        transformations |= Transformations::STRIP_16;
    }
    decoder.set_transformations(transformations);
    let mut reader = decoder.read_info().map_err(DecodeError::Png)?;
    let (color, depth) = reader.output_color_type();
    let wide = depth == BitDepth::Sixteen;
    let fourcc = match (color, wide) {
        (ColorType::Grayscale, false) => FourCc::R8,
        (ColorType::Grayscale, true) => FourCc::R16,
        (ColorType::Rgb, false) => FourCc::RGB3,
        (ColorType::Rgb, true) => FourCc::RG48,
        (ColorType::Rgba | ColorType::GrayscaleAlpha, false) => FourCc::RGBA,
        (ColorType::Rgba | ColorType::GrayscaleAlpha, true) => {
            return Err(DecodeError::Wide16WithAlpha);
        }
        (ColorType::Indexed, _) => {
            return Err(DecodeError::Eidos(failed(
                "decode_png",
                "palette left unexpanded",
            )));
        }
    };
    let size = reader
        .output_buffer_size()
        .ok_or(DecodeError::Eidos(failed(
            "decode_png",
            "image size overflows",
        )))?;
    let mut pixels = vec![0u8; size];
    let frame_info = reader.next_frame(&mut pixels).map_err(DecodeError::Png)?;
    pixels.truncate(frame_info.buffer_size());
    if wide {
        for sample in pixels.chunks_exact_mut(2) {
            sample.swap(0, 1);
        }
    }
    if color == ColorType::GrayscaleAlpha {
        pixels = pixels
            .chunks_exact(2)
            .flat_map(|pixel| [pixel[0], pixel[0], pixel[0], pixel[1]])
            .collect();
    }
    eidos_frame::from_bytes(fourcc, frame_info.width, frame_info.height, &pixels)
        .map_err(DecodeError::Eidos)
}

/// Encodes `frame` as PNG: grey (`R8`, `GREY`, `R16`), 8-bit packed RGB/BGR
/// with or without alpha (kept), and 16-bit RGB/BGR (`RG48`, `BG48`).
pub fn encode_png(frame: &FrameLease) -> EidosResult<Vec<u8>> {
    let mut out = Vec::new();
    write_png(frame, &mut out)?;
    Ok(out)
}

/// Writes `frame` to `writer` as [`encode_png`] encodes it.
pub fn write_png<W: Write>(frame: &FrameLease, writer: W) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let fourcc = descriptor.fourcc;
    // (color, depth, source bytes per pixel, BGR order)
    let (color, depth, bytes_per_pixel, bgr) = match FrameFormatClass::from_fourcc(fourcc) {
        FrameFormatClass::Luma8 => (ColorType::Grayscale, BitDepth::Eight, 1, false),
        FrameFormatClass::PackedColor(channels) => {
            let color = if channels.bytes_per_pixel() == 4 {
                ColorType::Rgba
            } else {
                ColorType::Rgb
            };
            let bgr = matches!(channels, PackedChannels::Bgr | PackedChannels::Bgra);
            (color, BitDepth::Eight, channels.bytes_per_pixel(), bgr)
        }
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16) => {
            (ColorType::Grayscale, BitDepth::Sixteen, 2, false)
        }
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16) => {
            (ColorType::Rgb, BitDepth::Sixteen, 6, false)
        }
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Bgr16) => {
            (ColorType::Rgb, BitDepth::Sixteen, 6, true)
        }
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    frame.validate_plane_layouts()?;
    let width = descriptor.width as usize;
    let row_bytes = width * bytes_per_pixel;
    let mut pixels = Vec::with_capacity(row_bytes * descriptor.height as usize);
    for row in frame
        .visible_rows(0)?
        .iter()
        .take(descriptor.height as usize)
    {
        let row = row
            .data()
            .get(..row_bytes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "frame row is shorter than its visible width",
            })?;
        let start = pixels.len();
        pixels.extend_from_slice(row);
        let row = &mut pixels[start..];
        let sample = if depth == BitDepth::Sixteen { 2 } else { 1 };
        if bgr {
            for pixel in row.chunks_exact_mut(bytes_per_pixel) {
                for byte in 0..sample {
                    pixel.swap(byte, 2 * sample + byte);
                }
            }
        }
        if sample == 2 {
            for value in row.chunks_exact_mut(2) {
                value.swap(0, 1);
            }
        }
    }
    let mut encoder = png::Encoder::new(writer, descriptor.width, descriptor.height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    let mut png_writer = encoder
        .write_header()
        .map_err(|err| failed("encode_png", &err.to_string()))?;
    png_writer
        .write_image_data(&pixels)
        .map_err(|err| failed("encode_png", &err.to_string()))?;
    png_writer
        .finish()
        .map_err(|err| failed("encode_png", &err.to_string()))
}

fn failed(operation: &str, reason: &str) -> EidosError {
    EidosError::OperationFailed {
        context: format!("eidos-io::{operation}"),
        reason: reason.to_owned(),
    }
}
