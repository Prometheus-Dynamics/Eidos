use crate::helpers::{first_plane_bytes_per_pixel, validate_compatible_format};
use crate::{
    EidosResult, FrameWarper, Interpolation, PointF, RemapArgs, Remapper, WarpAffineArgs,
    WarpPerspectiveArgs,
};
use eidos_core::EidosError;
use eidos_frame::{
    FrameFormatClass, validate_no_alias_if_required, validate_readable, validate_writable,
};
use eidos_sampling::{BorderMode, border_coord};

impl Remapper {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: RemapArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        let expected =
            dst_width
                .checked_mul(dst_height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "remap destination dimensions overflowed",
                })?;
        if args.map.len() != expected {
            return Err(EidosError::IncompatibleFrames {
                reason: "remap map point count must match destination dimensions",
            });
        }
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && is_identity_remap(args.map, dst_width)
        {
            return copy_first_plane(args.src, args.dst);
        }
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| args.map[y * dst_width + x],
        )
    }
}

impl FrameWarper {
    pub fn new() -> Self {
        Self
    }

    pub fn warp_affine(&mut self, args: WarpAffineArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        if args.interpolation == Interpolation::Nearest
            && args.border == BorderMode::Clamp
            && args.dst_to_src == crate::AffineTransform::IDENTITY
        {
            return copy_first_plane(args.src, args.dst);
        }
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| {
                args.dst_to_src.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            },
        )
    }

    pub fn warp_perspective(&mut self, args: WarpPerspectiveArgs<'_>) -> EidosResult<()> {
        validate_warp_frames(args.src, args.dst)?;
        remap_rows(
            args.src,
            args.dst,
            args.interpolation,
            args.border,
            |x, y| {
                args.dst_to_src
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap_or(PointF {
                        x: f32::NAN,
                        y: f32::NAN,
                    })
            },
        )
    }
}

fn copy_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let width_bytes = (src.descriptor().width as usize).checked_mul(bpp).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "warp copy row width overflowed",
        },
    )?;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy source row is outside frame data",
            });
            return;
        };
        let Some(src_data) = src_row.data().get(..width_bytes) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy source row is shorter than visible width",
            });
            return;
        };
        let Some(dst_data) = dst_row.data().get_mut(..width_bytes) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy destination row is shorter than visible width",
            });
            return;
        };
        dst_data.copy_from_slice(src_data);
    });
    result
}

fn is_identity_remap(map: &[PointF], width: usize) -> bool {
    if width == 0 {
        return map.is_empty();
    }
    map.chunks_exact(width).enumerate().all(|(y, row)| {
        let y = y as f32;
        row.iter()
            .enumerate()
            .all(|(x, point)| point.x == x as f32 && point.y == y)
    })
}

fn validate_warp_frames(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    validate_compatible_format(src, dst)?;
    validate_no_alias_if_required(src, dst)?;
    let readable = validate_readable(src)?;
    validate_writable(dst)?;
    match readable.format_class() {
        FrameFormatClass::Luma8 | FrameFormatClass::PackedColor(_) => Ok(()),
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: src.descriptor().fourcc,
        }),
    }
}

fn remap_rows<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    interpolation: Interpolation,
    border: BorderMode,
    mut map: F,
) -> EidosResult<()>
where
    F: FnMut(usize, usize) -> PointF,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        for dx in 0..dst_width {
            let point = map(dx, dy);
            let sample = match interpolation {
                Interpolation::Nearest => {
                    sample_nearest(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Linear => {
                    sample_linear(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {
                    Err(EidosError::IncompatibleFrames {
                        reason: "warp/remap supports nearest and linear interpolation",
                    })
                }
            };
            let sample = match sample {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let dst_start = dx * bpp;
            let Some(dst_pixel) = dst_row.data().get_mut(dst_start..dst_start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "warp destination pixel is outside row data",
                });
                return;
            };
            dst_pixel.copy_from_slice(&sample[..bpp]);
        }
    });
    result
}

fn sample_nearest(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        point.x.round() as i32,
        point.y.round() as i32,
    )
}

fn sample_linear(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    let x0 = point.x.floor();
    let y0 = point.y.floor();
    let wx = point.x - x0;
    let wy = point.y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let p00 = sample_integer(rows, width, height, bpp, border, x0, y0)?;
    let p10 = sample_integer(rows, width, height, bpp, border, x0.saturating_add(1), y0)?;
    let p01 = sample_integer(rows, width, height, bpp, border, x0, y0.saturating_add(1))?;
    let p11 = sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        x0.saturating_add(1),
        y0.saturating_add(1),
    )?;
    let mut out = [0u8; 4];
    for channel in 0..bpp {
        let top = (p00[channel] as f32).mul_add(1.0 - wx, p10[channel] as f32 * wx);
        let bottom = (p01[channel] as f32).mul_add(1.0 - wx, p11[channel] as f32 * wx);
        out[channel] = top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8;
    }
    Ok(out)
}

fn sample_integer(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    x: i32,
    y: i32,
) -> EidosResult<[u8; 4]> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return constant_or_invalid(border);
    };
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let start = x
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp source pixel byte offset overflowed",
        })?;
    let pixel = row
        .data()
        .get(start..start + bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp source pixel is outside row data",
        })?;
    let mut out = [0u8; 4];
    out[..bpp].copy_from_slice(pixel);
    Ok(out)
}

fn constant_or_invalid(border: BorderMode) -> EidosResult<[u8; 4]> {
    match border {
        BorderMode::Constant(value) => Ok([value; 4]),
        BorderMode::Transparent => Ok([0; 4]),
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            })
        }
    }
}
