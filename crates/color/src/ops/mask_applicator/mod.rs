use super::*;
impl MaskApplicator {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ApplyMaskArgs<'_>) -> EidosResult<()> {
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        validate_same_dimensions(args.mask.as_frame(), args.frame)?;
        validate_mask_dst(args.mask)?;
        let width = args.frame.plane_shape(0)?.width;
        let bpp = channels.bytes_per_pixel();
        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let mut frame_rows = args.frame.visible_rows_mut(0)?;
        let mut result = Ok(());
        frame_rows.for_each_row_mut(|y, mut frame_row| {
            if result.is_err() {
                return;
            }
            let Some(mask_row) = mask_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "apply-mask row is outside mask data",
                });
                return;
            };
            for x in 0..width {
                if mask_row.data()[x] != 0 {
                    continue;
                }
                let start = match x.checked_mul(bpp) {
                    Some(start) => start,
                    None => {
                        result = Err(EidosError::InvalidFrameDescriptor {
                            reason: "apply-mask pixel offset overflowed",
                        });
                        return;
                    }
                };
                let Some(pixel) = frame_row.data().get_mut(start..start + bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "apply-mask pixel is outside row data",
                    });
                    return;
                };
                pixel[0] = 0;
                pixel[1] = 0;
                pixel[2] = 0;
            }
        });
        result
    }
}
