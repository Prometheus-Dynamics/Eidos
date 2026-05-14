pub(crate) use crate::pixels::write_pixel;
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, Rgba8,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{
    FrameFormatClass, PackedOverlayBlendMode, mask_apply_rgba_additive_packed_row,
    mask_apply_rgba_replace_packed_row, mask_apply_rgba_source_over_packed_row, overlay_packed_row,
    packed_color_source, validate_writable,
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
            match self.config.blend {
                BlendMode::Replace => {
                    mask_apply_rgba_replace_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        self.color,
                    );
                }
                BlendMode::SourceOver => {
                    mask_apply_rgba_source_over_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        self.color,
                    );
                }
                BlendMode::Additive => {
                    mask_apply_rgba_additive_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        self.color,
                    );
                }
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
        let dst_channels = match validate_writable(args.dst)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.dst.descriptor().fourcc,
                });
            }
        };
        let width = args.dst.descriptor().width as usize;
        let src_visible_rows = src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;
        let mut result = Ok(());
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            let Some(src_visible_row) = src_visible_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "frame overlay source row is outside row data",
                });
                return;
            };
            result = write_frame_overlay_row(
                src_channels,
                dst_channels,
                width,
                src_visible_row.data(),
                dst_row.data(),
                self.config.blend,
            );
        });
        result
    }
}

fn write_frame_overlay_row(
    src_channels: eidos_frame::PackedChannels,
    dst_channels: eidos_frame::PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: BlendMode,
) -> EidosResult<()> {
    let blend = match blend {
        BlendMode::Replace => PackedOverlayBlendMode::Replace,
        BlendMode::SourceOver => PackedOverlayBlendMode::SourceOver,
        BlendMode::Additive => PackedOverlayBlendMode::Additive,
    };
    overlay_packed_row(src_channels, dst_channels, width, src, dst, blend)
}
