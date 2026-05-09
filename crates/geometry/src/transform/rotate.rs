use super::*;

impl FrameRotator {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: RotateArgs<'_>) -> EidosResult<()> {
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let readable = validate_readable(args.src)?;
        validate_writable(args.dst)?;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        match args.rotation {
            Rotation::Rotate180 if dst_width != src_width || dst_height != src_height => {
                return Err(EidosError::IncompatibleFrames {
                    reason: "180-degree rotation requires matching dimensions",
                });
            }
            Rotation::Rotate90 | Rotation::Rotate270
                if dst_width != src_height || dst_height != src_width =>
            {
                return Err(EidosError::IncompatibleFrames {
                    reason: "90/270-degree rotation requires swapped dimensions",
                });
            }
            _ => {}
        }
        let bpp = first_plane_bytes_per_pixel(readable.format_class())?;
        let src_rows = args.src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;

        let mut result = Ok(());
        dst_rows.for_each_row_mut(|dy, mut dst_row| {
            if result.is_err() {
                return;
            }
            if matches!(args.rotation, Rotation::Rotate180) {
                let sy = src_height - 1 - dy;
                let Some(src_row) = src_rows.row(sy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "rotate source row is outside frame data",
                    });
                    return;
                };
                let row_len = src_width.saturating_mul(bpp);
                if let (Some(src), Some(dst)) = (
                    src_row.data().get(..row_len),
                    dst_row.data().get_mut(..row_len),
                ) {
                    if bpp == 1 {
                        for (dst, src) in dst.iter_mut().zip(src.iter().rev()) {
                            *dst = *src;
                        }
                        return;
                    }
                    for (dst_pixel, src_pixel) in dst
                        .chunks_exact_mut(bpp)
                        .zip(src.chunks_exact(bpp).rev())
                        .take(src_width)
                    {
                        dst_pixel.copy_from_slice(src_pixel);
                    }
                    return;
                }
            }
            for dx in 0..dst_width {
                let (sx, sy) = match args.rotation {
                    Rotation::Rotate90 => (dy, src_height - 1 - dx),
                    Rotation::Rotate180 => (src_width - 1 - dx, src_height - 1 - dy),
                    Rotation::Rotate270 => (src_width - 1 - dy, dx),
                };
                let Some(src_row) = src_rows.row(sy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "rotate source row is outside frame data",
                    });
                    return;
                };
                if let Err(err) = copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "rotate")
                {
                    result = Err(err);
                    return;
                }
            }
        });
        result
    }
}
