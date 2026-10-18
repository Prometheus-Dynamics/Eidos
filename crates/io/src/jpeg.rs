//! JPEG decode (feature `jpeg`), from bytes or any reader. Greyscale JPEGs
//! give `R8` frames, every other one `RGB3`. There is no encoder.

use std::io::Read;

use eidos_core::{EidosError, EidosResult, FourCc, FrameLease};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

/// Decodes one JPEG image from `bytes` (timestamp 0).
pub fn decode_jpeg(bytes: &[u8]) -> EidosResult<FrameLease> {
    let mut probe = JpegDecoder::new(ZCursor::new(bytes));
    probe.decode_headers().map_err(failed)?;
    let grey = probe.input_colorspace() == Some(ColorSpace::Luma);
    let (out_colorspace, fourcc) = if grey {
        (ColorSpace::Luma, FourCc::R8)
    } else {
        (ColorSpace::RGB, FourCc::RGB3)
    };
    let mut decoder = JpegDecoder::new_with_options(
        ZCursor::new(bytes),
        DecoderOptions::default().jpeg_set_out_colorspace(out_colorspace),
    );
    let pixels = decoder.decode().map_err(failed)?;
    let info = decoder.info().ok_or_else(|| EidosError::OperationFailed {
        context: "eidos-io::decode_jpeg".to_owned(),
        reason: "headers missing after decode".to_owned(),
    })?;
    eidos_frame::from_bytes(
        fourcc,
        u32::from(info.width),
        u32::from(info.height),
        &pixels,
    )
}

/// Reads `reader` to its end and decodes it as one JPEG image.
pub fn read_jpeg<R: Read + ?Sized>(reader: &mut R) -> EidosResult<FrameLease> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    decode_jpeg(&bytes)
}

fn failed(err: zune_jpeg::errors::DecodeErrors) -> EidosError {
    EidosError::OperationFailed {
        context: "eidos-io::decode_jpeg".to_owned(),
        reason: err.to_string(),
    }
}
