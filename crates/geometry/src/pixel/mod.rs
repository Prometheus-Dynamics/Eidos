use crate::{EidosResult, PixelValue, PointI};
use eidos_core::{EidosError, FourCc, FrameLease, FrameLeaseCompat as _};
use eidos_frame::{
    FrameFormatClass, read_pixel_value, validate_readable, validate_writable, write_pixel_value,
};

pub fn sample_pixel(frame: &FrameLease, point: PointI) -> EidosResult<PixelValue> {
    if point.x < 0 || point.y < 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "pixel coordinates must be non-negative",
        });
    }
    let readable = validate_readable(frame)?;
    let width = frame.descriptor().width as i32;
    let height = frame.descriptor().height as i32;
    if point.x >= width || point.y >= height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "pixel coordinates are outside frame bounds",
        });
    }
    let rows = frame.visible_rows(0)?;
    let row = rows
        .row(point.y as usize)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "pixel row is outside frame data",
        })?;
    read_pixel_at(
        row.data(),
        point.x as usize,
        readable.format_class(),
        frame.descriptor().fourcc,
    )
}

pub fn write_pixel(frame: &mut FrameLease, point: PointI, value: PixelValue) -> EidosResult<()> {
    if point.x < 0 || point.y < 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "pixel coordinates must be non-negative",
        });
    }
    let descriptor = frame.descriptor();
    if point.x >= descriptor.width as i32 || point.y >= descriptor.height as i32 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "pixel coordinates are outside frame bounds",
        });
    }
    let format_class = validate_writable(frame)?.format_class();
    let fourcc = descriptor.fourcc;
    let mut rows = frame.visible_rows_mut(0)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if y != point.y as usize || result.is_err() {
            return;
        }
        result = write_pixel_at(row.data(), point.x as usize, format_class, fourcc, value);
    });
    result
}
fn read_pixel_at(
    row: &[u8],
    x: usize,
    format_class: FrameFormatClass,
    fourcc: FourCc,
) -> EidosResult<PixelValue> {
    match format_class {
        FrameFormatClass::Luma8 => {
            row.get(x)
                .copied()
                .map(PixelValue::luma)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "luma pixel is outside row data",
                })
        }
        FrameFormatClass::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            let pixel = row
                .get(start..start + bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed pixel is outside row data",
                })?;
            Ok(read_pixel_value(pixel, channels))
        }
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

fn write_pixel_at(
    row: &mut [u8],
    x: usize,
    format_class: FrameFormatClass,
    fourcc: FourCc,
    value: PixelValue,
) -> EidosResult<()> {
    match format_class {
        FrameFormatClass::Luma8 => {
            let pixel = row.get_mut(x).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma pixel is outside row data",
            })?;
            *pixel = value.r;
            Ok(())
        }
        FrameFormatClass::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            let pixel =
                row.get_mut(start..start + bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "packed pixel is outside row data",
                    })?;
            write_pixel_value(pixel, channels, value);
            Ok(())
        }
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}
