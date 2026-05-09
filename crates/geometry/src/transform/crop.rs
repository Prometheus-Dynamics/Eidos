use super::*;

impl FrameCropper {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: CropArgs<'_>) -> EidosResult<()> {
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let readable = validate_readable(args.src)?;
        validate_writable(args.dst)?;
        let bounds = RectI {
            x: 0,
            y: 0,
            width: args.src.descriptor().width,
            height: args.src.descriptor().height,
        };
        let rect = args.rect.clipped_to(bounds);
        if rect.width != args.dst.descriptor().width || rect.height != args.dst.descriptor().height
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "crop destination dimensions must match clipped crop rectangle",
            });
        }
        let bpp = first_plane_bytes_per_pixel(readable.format_class())?;
        let dst_width = args.dst.descriptor().width as usize;
        let src_rows = args.src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;

        let mut result = Ok(());
        dst_rows.for_each_row_mut(|dy, mut dst_row| {
            if result.is_err() {
                return;
            }
            let sy = rect.y as usize + dy;
            let Some(src_row) = src_rows.row(sy) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "crop source row is outside frame data",
                });
                return;
            };
            let src_start = (rect.x as usize).saturating_mul(bpp);
            let len = dst_width.saturating_mul(bpp);
            if let (Some(src), Some(dst)) = (
                src_row.data().get(src_start..src_start.saturating_add(len)),
                dst_row.data().get_mut(..len),
            ) {
                dst.copy_from_slice(src);
                return;
            }
            for dx in 0..dst_width {
                let sx = rect.x as usize + dx;
                if let Err(err) = copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "crop") {
                    result = Err(err);
                    return;
                }
            }
        });
        result
    }
}
