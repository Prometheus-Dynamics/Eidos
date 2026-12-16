//! PGM/PPM over `std::io::Read`/`Write` and byte slices: plain (`P2`/`P3`)
//! and raw (`P5`/`P6`) encodings, 8-bit and 16-bit samples.
//!
//! Decoding keeps the file's sample values as they are (no rescaling to the
//! full range): a max value up to 255 gives `R8`/`RGB3`, a larger one gives
//! `R16`/`RG48` with the samples in the frame's little-endian order. The
//! header's max value comes back with the frame so a caller can rescale.

use std::io::{self, Read, Write};

use eidos_core::prelude::*;
use eidos_core::{EidosError, EidosResult, FourCc, FrameLease};
use eidos_frame::{FrameFormatClass, HighBitDepthKind, PackedChannels};

/// Which Netpbm image a header names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PnmKind {
    /// Greyscale (`P2`/`P5`).
    Pgm,
    /// RGB (`P3`/`P6`).
    Ppm,
}

/// How the raster is stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PnmEncoding {
    /// Raw binary samples (`P5`/`P6`); 16-bit samples are big-endian.
    #[default]
    Binary,
    /// Decimal ASCII samples (`P2`/`P3`).
    Ascii,
}

impl PnmKind {
    fn magic(self, encoding: PnmEncoding) -> &'static str {
        match (self, encoding) {
            (Self::Pgm, PnmEncoding::Ascii) => "P2",
            (Self::Ppm, PnmEncoding::Ascii) => "P3",
            (Self::Pgm, PnmEncoding::Binary) => "P5",
            (Self::Ppm, PnmEncoding::Binary) => "P6",
        }
    }

    fn channels(self) -> usize {
        match self {
            Self::Pgm => 1,
            Self::Ppm => 3,
        }
    }
}

/// A decoded PGM/PPM image.
pub struct DecodedPnm {
    /// `R8`, `RGB3`, `R16` or `RG48`, timestamp 0.
    pub frame: FrameLease,
    pub kind: PnmKind,
    pub encoding: PnmEncoding,
    /// The header's max value; samples are in `0..=max_value`.
    pub max_value: u16,
}

/// Decodes one PGM/PPM image from `bytes`. Anything but whitespace after the
/// image is an error; use [`read_pnm`] to read one image of several.
pub fn decode_pnm(bytes: &[u8]) -> EidosResult<DecodedPnm> {
    let mut rest = bytes;
    let image = read_pnm(&mut rest)?;
    if !rest.iter().all(u8::is_ascii_whitespace) {
        return Err(invalid("PNM data continues after the raster"));
    }
    Ok(image)
}

/// Reads one PGM/PPM image from `reader`, consuming no bytes past it, so
/// concatenated images read one call at a time. The header and ASCII rasters
/// are read a byte at a time: give it a buffered reader.
pub fn read_pnm<R: Read + ?Sized>(reader: &mut R) -> EidosResult<DecodedPnm> {
    let mut input = ByteInput {
        reader,
        pending: None,
    };
    let magic = input
        .token()?
        .ok_or(invalid("PNM header is missing magic"))?;
    let (kind, encoding) = match magic.as_slice() {
        b"P2" => (PnmKind::Pgm, PnmEncoding::Ascii),
        b"P3" => (PnmKind::Ppm, PnmEncoding::Ascii),
        b"P5" => (PnmKind::Pgm, PnmEncoding::Binary),
        b"P6" => (PnmKind::Ppm, PnmEncoding::Binary),
        _ => return Err(invalid("PNM magic is not P2, P3, P5 or P6")),
    };
    let width = input.header_number("PNM header is missing width")?;
    let height = input.header_number("PNM header is missing height")?;
    let max_value = input.header_number("PNM header is missing max value")?;
    if width == 0 || height == 0 {
        return Err(invalid("PNM width and height must be non-zero"));
    }
    let max_value = u16::try_from(max_value)
        .ok()
        .filter(|value| *value != 0)
        .ok_or(invalid("PNM max value must be in 1..=65535"))?;
    // The header token reader stops on one whitespace byte; a comment there
    // would leave it pending.
    if encoding == PnmEncoding::Binary && input.pending.is_some() {
        return Err(invalid("PNM header is missing raster delimiter"));
    }
    let wide = max_value > 255;
    let samples = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(kind.channels()))
        .ok_or(invalid("PNM raster size overflowed"))?;
    let sample_bytes = if wide { 2 } else { 1 };
    let raster_len = samples
        .checked_mul(sample_bytes)
        .ok_or(invalid("PNM raster size overflowed"))?;
    let mut pixels = Vec::new();
    match encoding {
        PnmEncoding::Binary => {
            (&mut *input.reader)
                .take(raster_len as u64)
                .read_to_end(&mut pixels)?;
            if pixels.len() != raster_len {
                return Err(invalid("PNM raster is shorter than the header says"));
            }
            if wide {
                for sample in pixels.chunks_exact_mut(2) {
                    sample.swap(0, 1);
                }
            }
            check_max(&pixels, wide, max_value)?;
        }
        PnmEncoding::Ascii => {
            for _ in 0..samples {
                let value = input
                    .token()?
                    .ok_or(invalid("PNM raster is shorter than the header says"))
                    .and_then(|token| parse_number(&token))?;
                let value = u16::try_from(value)
                    .ok()
                    .filter(|value| *value <= max_value)
                    .ok_or(invalid("PNM sample exceeds the max value"))?;
                if wide {
                    pixels.extend_from_slice(&value.to_le_bytes());
                } else {
                    pixels.push(value as u8);
                }
            }
        }
    }
    let fourcc = match (kind, wide) {
        (PnmKind::Pgm, false) => FourCc::R8,
        (PnmKind::Ppm, false) => FourCc::RGB3,
        (PnmKind::Pgm, true) => FourCc::R16,
        (PnmKind::Ppm, true) => FourCc::RG48,
    };
    let frame = eidos_frame::from_bytes(fourcc, width, height, &pixels)?;
    Ok(DecodedPnm {
        frame,
        kind,
        encoding,
        max_value,
    })
}

/// Encodes `frame` as PGM (`R8`, `GREY`, `R16`) or PPM (8-bit packed RGB/BGR
/// with or without alpha, which is dropped, and `RG48`/`BG48`).
pub fn encode_pnm(frame: &FrameLease, encoding: PnmEncoding) -> EidosResult<Vec<u8>> {
    let mut out = Vec::new();
    write_pnm(frame, encoding, &mut out)?;
    Ok(out)
}

/// Writes `frame` to `writer` as [`encode_pnm`] encodes it, a row at a time.
pub fn write_pnm<W: Write + ?Sized>(
    frame: &FrameLease,
    encoding: PnmEncoding,
    writer: &mut W,
) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let fourcc = descriptor.fourcc;
    let source = match FrameFormatClass::from_fourcc(fourcc) {
        FrameFormatClass::Luma8 => PnmSource::Luma8,
        FrameFormatClass::PackedColor(channels) => PnmSource::Color8(channels),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16) => PnmSource::Luma16,
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16) => {
            PnmSource::Color16 { bgr: false }
        }
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Bgr16) => PnmSource::Color16 { bgr: true },
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    frame.validate_plane_layouts()?;
    let (kind, max_value) = source.kind_and_max();
    write!(
        writer,
        "{}\n{} {}\n{}\n",
        kind.magic(encoding),
        descriptor.width,
        descriptor.height,
        max_value
    )?;
    let width = descriptor.width as usize;
    let mut samples: Vec<u16> = Vec::with_capacity(width * kind.channels());
    let mut line = Vec::new();
    for row in frame
        .visible_rows(0)?
        .iter()
        .take(descriptor.height as usize)
    {
        samples.clear();
        source.push_row_samples(row.data(), width, &mut samples)?;
        line.clear();
        match encoding {
            PnmEncoding::Binary if max_value > 255 => {
                for sample in &samples {
                    line.extend_from_slice(&sample.to_be_bytes());
                }
            }
            PnmEncoding::Binary => line.extend(samples.iter().map(|sample| *sample as u8)),
            PnmEncoding::Ascii => push_ascii_row(&samples, &mut line),
        }
        writer.write_all(&line)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum PnmSource {
    Luma8,
    Color8(PackedChannels),
    Luma16,
    Color16 { bgr: bool },
}

impl PnmSource {
    fn kind_and_max(self) -> (PnmKind, u16) {
        match self {
            Self::Luma8 => (PnmKind::Pgm, 255),
            Self::Color8(_) => (PnmKind::Ppm, 255),
            Self::Luma16 => (PnmKind::Pgm, u16::MAX),
            Self::Color16 { .. } => (PnmKind::Ppm, u16::MAX),
        }
    }

    fn push_row_samples(self, row: &[u8], width: usize, out: &mut Vec<u16>) -> EidosResult<()> {
        let bytes_per_pixel = match self {
            Self::Luma8 => 1,
            Self::Color8(channels) => channels.bytes_per_pixel(),
            Self::Luma16 => 2,
            Self::Color16 { .. } => 6,
        };
        let row = width
            .checked_mul(bytes_per_pixel)
            .and_then(|len| row.get(..len))
            .ok_or(invalid("frame row is shorter than its visible width"))?;
        match self {
            Self::Luma8 => out.extend(row.iter().map(|value| u16::from(*value))),
            Self::Color8(channels) => {
                let bgr = matches!(channels, PackedChannels::Bgr | PackedChannels::Bgra);
                for pixel in row.chunks_exact(bytes_per_pixel) {
                    let (r, b) = if bgr {
                        (pixel[2], pixel[0])
                    } else {
                        (pixel[0], pixel[2])
                    };
                    out.extend([u16::from(r), u16::from(pixel[1]), u16::from(b)]);
                }
            }
            Self::Luma16 => out.extend(
                row.chunks_exact(2)
                    .map(|sample| u16::from_le_bytes([sample[0], sample[1]])),
            ),
            Self::Color16 { bgr } => {
                for pixel in row.chunks_exact(6) {
                    let mut rgb = [0u16; 3];
                    for (value, sample) in rgb.iter_mut().zip(pixel.chunks_exact(2)) {
                        *value = u16::from_le_bytes([sample[0], sample[1]]);
                    }
                    if bgr {
                        rgb.swap(0, 2);
                    }
                    out.extend(rgb);
                }
            }
        }
        Ok(())
    }
}

/// Netpbm asks for plain-format lines of at most 70 characters.
const ASCII_LINE_LIMIT: usize = 70;

fn push_ascii_row(samples: &[u16], line: &mut Vec<u8>) {
    let mut column = 0usize;
    let mut digits = [0u8; 5];
    for sample in samples {
        let text = format_decimal(*sample, &mut digits);
        if column > 0 {
            if column + 1 + text.len() > ASCII_LINE_LIMIT {
                line.push(b'\n');
                column = 0;
            } else {
                line.push(b' ');
                column += 1;
            }
        }
        line.extend_from_slice(text);
        column += text.len();
    }
    line.push(b'\n');
}

fn format_decimal(mut value: u16, digits: &mut [u8; 5]) -> &[u8] {
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            return &digits[start..];
        }
    }
}

fn check_max(pixels: &[u8], wide: bool, max_value: u16) -> EidosResult<()> {
    let exceeds = if wide {
        pixels
            .chunks_exact(2)
            .any(|sample| u16::from_le_bytes([sample[0], sample[1]]) > max_value)
    } else {
        max_value < 255 && pixels.iter().any(|value| u16::from(*value) > max_value)
    };
    if exceeds {
        Err(invalid("PNM sample exceeds the max value"))
    } else {
        Ok(())
    }
}

fn parse_number(token: &[u8]) -> EidosResult<u32> {
    std::str::from_utf8(token)
        .ok()
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse::<u32>().ok())
        .ok_or(invalid("PNM numeric value is invalid"))
}

fn invalid(reason: &'static str) -> EidosError {
    EidosError::InvalidFrameDescriptor { reason }
}

/// Byte-at-a-time tokens over a reader. A token ends at (and consumes) one
/// whitespace byte; a `#` ending one is kept for the next call.
struct ByteInput<'r, R: Read + ?Sized> {
    reader: &'r mut R,
    pending: Option<u8>,
}

impl<R: Read + ?Sized> ByteInput<'_, R> {
    fn next_byte(&mut self) -> EidosResult<Option<u8>> {
        if let Some(byte) = self.pending.take() {
            return Ok(Some(byte));
        }
        let mut byte = [0u8];
        loop {
            match self.reader.read(&mut byte) {
                Ok(0) => return Ok(None),
                Ok(_) => return Ok(Some(byte[0])),
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
                Err(err) => return Err(err.into()),
            }
        }
    }

    fn token(&mut self) -> EidosResult<Option<Vec<u8>>> {
        let first = loop {
            match self.next_byte()? {
                None => return Ok(None),
                Some(byte) if byte.is_ascii_whitespace() => {}
                Some(b'#') => while !matches!(self.next_byte()?, None | Some(b'\n' | b'\r')) {},
                Some(byte) => break byte,
            }
        };
        let mut token = vec![first];
        loop {
            match self.next_byte()? {
                None => break,
                Some(byte) if byte.is_ascii_whitespace() => break,
                Some(b'#') => {
                    self.pending = Some(b'#');
                    break;
                }
                Some(byte) => token.push(byte),
            }
            if token.len() > 16 {
                return Err(invalid("PNM token is too long"));
            }
        }
        Ok(Some(token))
    }

    fn header_number(&mut self, missing: &'static str) -> EidosResult<u32> {
        let token = self.token()?.ok_or(invalid(missing))?;
        parse_number(&token)
    }
}
