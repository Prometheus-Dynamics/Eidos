//! The decoders as catalog entries (`eidos_core::catalog`): an encoded
//! file's bytes in, a frame out.

use eidos_core::catalog::{
    CatalogOp, IoKind, NoParams, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
    no_paths,
};
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosError, EidosResult, FourCc, FrameLease};
use eidos_frame::catalog::ensure_frame;

use crate::pnm::parse_pnm;

const BYTES_IN: &[OpPort] = &[OpPort::new("bytes", IoKind::Bytes)];
const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];

/// Writes `bytes`, `row_bytes` per row `stride` apart, into the visible rows
/// of `dst`'s first plane.
fn write_rows(
    bytes: &[u8],
    row_bytes: usize,
    stride: usize,
    dst: &mut FrameLease,
) -> EidosResult<()> {
    let height = dst.format().resolution.height.get() as usize;
    if height > 0 && bytes.len() < (height - 1) * stride + row_bytes {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "encoded pixels are shorter than the frame",
        });
    }
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        let start = y * stride;
        let data = row.data();
        let len = data.len().min(row_bytes);
        data[..len].copy_from_slice(&bytes[start..start + len]);
    });
    Ok(())
}

/// `io.decode_pgm` and `io.decode_ppm`.
struct PnmOp {
    magic: &'static [u8],
    channels: usize,
    fourcc: FourCc,
}

impl CatalogOp for PnmOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let bytes = inputs.get::<Vec<u8>>(0)?;
        let (header, pixels) = parse_pnm(bytes, self.magic, self.channels)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, self.fourcc, header.width, header.height)?;
        let row_bytes = header.width as usize * self.channels;
        write_rows(pixels, row_bytes, row_bytes, dst)
    }
}

/// Pixel format of `io.raw_frame`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum RawFormat {
    /// One luma byte per pixel.
    R8,
    /// One luma byte per pixel (V4L2 `GREY`).
    Grey,
    /// Y0 U Y1 V, two bytes per pixel.
    Yuyv,
    Rgb3,
    Bgr3,
    Rgba,
    Bgra,
}

impl RawFormat {
    pub fn fourcc(self) -> FourCc {
        match self {
            Self::R8 => FourCc::R8,
            Self::Grey => FourCc::GREY,
            Self::Yuyv => FourCc::YUYV,
            Self::Rgb3 => FourCc::RGB3,
            Self::Bgr3 => FourCc::BGR3,
            Self::Rgba => FourCc::RGBA,
            Self::Bgra => FourCc::BGRA,
        }
    }

    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::R8 | Self::Grey => 1,
            Self::Yuyv => 2,
            Self::Rgb3 | Self::Bgr3 => 3,
            Self::Rgba | Self::Bgra => 4,
        }
    }
}

/// Parameters of `io.raw_frame`: the layout of the raw bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RawFrameParams {
    /// Pixel format.
    #[param(default = RawFormat::R8)]
    pub format: RawFormat,
    /// Width in pixels.
    #[param(default = 640, range(1, 16384), unit = "px")]
    pub width: u32,
    /// Height in pixels.
    #[param(default = 480, range(1, 16384), unit = "px")]
    pub height: u32,
    /// Bytes from one row to the next; 0 is tightly packed.
    #[param(default = 0, range(0, 1048576))]
    pub stride: usize,
}

struct RawFrameOp {
    params: RawFrameParams,
}

impl CatalogOp for RawFrameOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let bytes = inputs.get::<Vec<u8>>(0)?;
        let params = self.params;
        let row_bytes = params.width as usize * params.format.bytes_per_pixel();
        let stride = if params.stride == 0 {
            row_bytes
        } else {
            params.stride
        };
        if stride < row_bytes {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "raw frame stride is smaller than a row",
            });
        }
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, params.format.fourcc(), params.width, params.height)?;
        write_rows(bytes, row_bytes, stride, dst)
    }
}

/// Every decoder.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::IoPgmDecode,
        name: "io.decode_pgm",
        summary: "Decodes a binary PGM (P5, 8-bit) into an R8 frame.",
        inputs: BYTES_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| {
            boxed(PnmOp {
                magic: b"P5",
                channels: 1,
                fourcc: FourCc::R8,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::IoPpmDecode,
        name: "io.decode_ppm",
        summary: "Decodes a binary PPM (P6, 8-bit) into an RGB3 frame.",
        inputs: BYTES_IN,
        outputs: FRAME_OUT,
        params: NoParams::PARAMS,
        paths: no_paths,
        instantiate: |_| {
            boxed(PnmOp {
                magic: b"P6",
                channels: 3,
                fourcc: FourCc::RGB3,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::IoRawFrameDecode,
        name: "io.raw_frame",
        summary: "A frame from raw pixel bytes of a given format, size and stride.",
        inputs: BYTES_IN,
        outputs: FRAME_OUT,
        params: RawFrameParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(RawFrameOp {
                params: RawFrameParams::from_params(params),
            })
        },
    },
];
