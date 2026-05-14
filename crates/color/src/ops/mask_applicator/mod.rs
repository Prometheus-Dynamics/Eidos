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
            result = mask_clear_rgb_packed_row(channels, width, mask_row.data(), frame_row.data())
                .map(|_| ());
        });
        result
    }
}
