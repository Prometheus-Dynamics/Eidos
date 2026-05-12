use super::*;

impl FrameFlipper {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: FlipArgs<'_>) -> EidosResult<()> {
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let readable = validate_readable(args.src)?;
        validate_writable(args.dst)?;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        if args.dst.descriptor().width as usize != src_width
            || args.dst.descriptor().height as usize != src_height
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "flip destination dimensions must match source dimensions",
            });
        }
        let bpp = first_plane_bytes_per_pixel(readable.format_class())?;
        let src_rows = args.src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;

        let mut result = Ok(());
        dst_rows.for_each_row_mut(|dy, mut dst_row| {
            if result.is_err() {
                return;
            }
            let sy = match args.axis {
                FlipAxis::Vertical | FlipAxis::Both => src_height - 1 - dy,
                FlipAxis::Horizontal => dy,
            };
            let Some(src_row) = src_rows.row(sy) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "flip source row is outside frame data",
                });
                return;
            };
            let row_len = src_width.saturating_mul(bpp);
            if matches!(args.axis, FlipAxis::Vertical) {
                if let (Some(src), Some(dst)) = (
                    src_row.data().get(..row_len),
                    dst_row.data().get_mut(..row_len),
                ) {
                    dst.copy_from_slice(src);
                    return;
                }
            } else if let (Some(src), Some(dst)) = (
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
            for dx in 0..src_width {
                let sx = match args.axis {
                    FlipAxis::Horizontal | FlipAxis::Both => src_width - 1 - dx,
                    FlipAxis::Vertical => dx,
                };
                if let Err(err) = copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "flip") {
                    result = Err(err);
                    return;
                }
            }
        });
        result
    }
}
