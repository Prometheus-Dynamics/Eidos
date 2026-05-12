use super::*;
use crate::ops::baseline::{convert_packed_color, convert_packed_color_roi};
impl ChannelSwap {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, channel_swap_rows)
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| rgba)
    }
}

impl InPlaceChannelSwap {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        let width = args.frame.plane_shape(0)?.width;
        let bpp = channels.bytes_per_pixel();
        let mut rows = args.frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for pixel in row.data().chunks_exact_mut(bpp).take(width) {
                pixel.swap(0, 2);
            }
        });
        Ok(())
    }
}
