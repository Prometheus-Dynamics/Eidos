use crate::EidosResult;
use eidos_core::{EidosError, FrameLease};
use eidos_frame::{FrameFormatClass, visible_row_bytes};

pub(crate) fn validate_compatible_format(src: &FrameLease, dst: &FrameLease) -> EidosResult<()> {
    if src.descriptor().fourcc != dst.descriptor().fourcc {
        return Err(EidosError::IncompatibleFrames {
            reason: "source and destination formats differ",
        });
    }
    Ok(())
}

pub(crate) fn first_plane_bytes_per_pixel(format: FrameFormatClass) -> EidosResult<usize> {
    let row_bytes = visible_row_bytes(1, format).ok_or(EidosError::UnsupportedFormat {
        fourcc: eidos_core::FourCc::R8,
    })?;
    if matches!(format, FrameFormatClass::Nv12) {
        return Ok(1);
    }
    Ok(row_bytes)
}

pub(crate) fn copy_pixel(
    src: &[u8],
    dst: &mut [u8],
    sx: usize,
    dx: usize,
    bpp: usize,
    op: &'static str,
) -> EidosResult<()> {
    let src_start = sx
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "source pixel byte offset overflowed",
        })?;
    let dst_start = dx
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "destination pixel byte offset overflowed",
        })?;
    let src_pixel =
        src.get(src_start..src_start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: match op {
                    "resize" => "resize source pixel is outside row data",
                    "rotate" => "rotate source pixel is outside row data",
                    _ => "crop source pixel is outside row data",
                },
            })?;
    let dst_pixel =
        dst.get_mut(dst_start..dst_start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: match op {
                    "resize" => "resize destination pixel is outside row data",
                    "rotate" => "rotate destination pixel is outside row data",
                    _ => "crop destination pixel is outside row data",
                },
            })?;
    dst_pixel.copy_from_slice(src_pixel);
    Ok(())
}
