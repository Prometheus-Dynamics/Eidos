pub(crate) use crate::pixels::{read_pixel, write_pixel};
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, Rgba8,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{
    FrameFormatClass, mask_apply_rgba_replace_packed_row, packed_color_source,
    source_over_packed4_row, validate_writable,
};

impl MaskOverlay {
    pub fn new(color: Rgba8, config: DrawConfig) -> Self {
        Self { color, config }
    }

    pub fn apply(&mut self, args: MaskOverlayArgs<'_>) -> EidosResult<()> {
        eidos_frame::validate_same_dimensions(args.mask.as_frame(), args.frame)?;
        eidos_frame::validate_mask_dst(args.mask)?;
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        let descriptor = args.frame.descriptor();
        let width = descriptor.width as usize;
        let bpp = channels.bytes_per_pixel();
        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let mut frame_rows = args.frame.visible_rows_mut(0)?;
        let mut result = Ok(());
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            let Some(mask_row) = mask_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "mask overlay row is outside mask data",
                });
                return;
            };
            if self.config.blend == BlendMode::Replace {
                mask_apply_rgba_replace_packed_row(
                    channels,
                    width,
                    mask_row.data(),
                    row.data(),
                    self.color,
                );
                return;
            }
            for x in 0..width {
                if mask_row.data()[x] == 0 {
                    continue;
                }
                let start = x * bpp;
                let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "mask overlay pixel is outside row data",
                    });
                    return;
                };
                write_pixel(pixel, channels, self.color, self.config.blend);
            }
        });
        result
    }
}
impl FrameOverlay {
    pub fn new(config: DrawConfig) -> Self {
        Self { config }
    }

    pub fn apply(&mut self, args: FrameOverlayArgs<'_>) -> EidosResult<()> {
        let src = args.src.as_frame();
        eidos_frame::validate_same_dimensions(src, args.dst)?;
        eidos_frame::validate_no_alias_if_required(src, args.dst)?;

        let src_source = packed_color_source(src)?;
        let src_channels = src_source.channels();
        let src_rows = src_source.rows()?;
        let dst_channels = match validate_writable(args.dst)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.dst.descriptor().fourcc,
                });
            }
        };
        let width = args.dst.descriptor().width as usize;
        let dst_bpp = dst_channels.bytes_per_pixel();
        let src_visible_rows = src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;
        if self.config.blend == BlendMode::Replace && src_channels == dst_channels {
            let visible_bytes = width.saturating_mul(dst_bpp);
            let mut result = Ok(());
            dst_rows.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let Some(src_row) = src_visible_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay source row is outside row data",
                    });
                    return;
                };
                let Some(src_data) = src_row.data().get(..visible_bytes) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay source row is shorter than visible width",
                    });
                    return;
                };
                let Some(dst_data) = dst_row.data().get_mut(..visible_bytes) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay destination row is shorter than visible width",
                    });
                    return;
                };
                dst_data.copy_from_slice(src_data);
            });
            return result;
        }
        let mut result = Ok(());
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            let src_row = match src_rows.row(y) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if self.config.blend == BlendMode::SourceOver {
                let Some(src_visible_row) = src_visible_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay source row is outside row data",
                    });
                    return;
                };
                if source_over_packed4_row(
                    src_channels,
                    dst_channels,
                    width,
                    src_visible_row.data(),
                    dst_row.data(),
                ) {
                    return;
                }
            }
            for x in 0..width {
                let src_pixel = match src_row.pixel(x) {
                    Ok(pixel) => pixel,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                let start = x * dst_bpp;
                let Some(dst_pixel) = dst_row.data().get_mut(start..start + dst_bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay destination pixel is outside row data",
                    });
                    return;
                };
                write_pixel(
                    dst_pixel,
                    dst_channels,
                    read_pixel(src_pixel, src_channels),
                    self.config.blend,
                );
            }
        });
        result
    }
}
