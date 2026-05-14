pub(crate) use crate::pixels::write_pixel;
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, PreparedFrameOverlayArgs, PreparedMaskOverlayArgs,
    PreparedOverlayWindow, Rgba8,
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
        let window = PreparedOverlayWindow::from_mask(args.mask);
        self.apply_window(args.frame, args.mask, window)
    }

    pub fn apply_prepared(&mut self, args: PreparedMaskOverlayArgs<'_>) -> EidosResult<()> {
        self.apply_window(args.frame, args.mask, args.window)
    }

    fn apply_window(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        mask: &eidos_core::MaskFrame,
        window: PreparedOverlayWindow,
    ) -> EidosResult<()> {
        validate_window(
            "mask overlay",
            window,
            mask.as_frame().descriptor().width,
            mask.as_frame().descriptor().height,
        )?;
        validate_window(
            "mask overlay",
            window,
            frame.descriptor().width,
            frame.descriptor().height,
        )?;
        eidos_frame::validate_same_dimensions(mask.as_frame(), frame)?;
        eidos_frame::validate_mask_dst(mask)?;
        let writable = validate_writable(frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: frame.descriptor().fourcc,
                });
            }
        };
        let width = window.width as usize;
        let mask_rows = mask.as_frame().visible_rows(0)?;
        let mut frame_rows = frame.visible_rows_mut(0)?;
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
        let window = PreparedOverlayWindow::from_overlay_frame(args.src);
        self.apply_window(args.src, args.dst, window)
    }

    pub fn apply_prepared(&mut self, args: PreparedFrameOverlayArgs<'_>) -> EidosResult<()> {
        self.apply_window(args.src, args.dst, args.window)
    }

    fn apply_window(
        &mut self,
        src_overlay: &crate::OverlayFrame,
        dst: &mut eidos_core::FrameLease,
        window: PreparedOverlayWindow,
    ) -> EidosResult<()> {
        validate_window(
            "frame overlay",
            window,
            src_overlay.as_frame().descriptor().width,
            src_overlay.as_frame().descriptor().height,
        )?;
        validate_window(
            "frame overlay",
            window,
            dst.descriptor().width,
            dst.descriptor().height,
        )?;
        let src = src_overlay.as_frame();
        eidos_frame::validate_same_dimensions(src, dst)?;
        eidos_frame::validate_no_alias_if_required(src, dst)?;

        let src_source = packed_color_source(src)?;
        let src_channels = src_source.channels();
        let dst_channels = match validate_writable(dst)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: dst.descriptor().fourcc,
                });
            }
        };
        let width = window.width as usize;
        let src_visible_rows = src.visible_rows(0)?;
        let mut dst_rows = dst.visible_rows_mut(0)?;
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

fn validate_window(
    operation: &'static str,
    window: PreparedOverlayWindow,
    width: u32,
    height: u32,
) -> EidosResult<()> {
    if window.width != width || window.height != height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: match operation {
                "mask overlay" => "prepared mask overlay window does not match frame dimensions",
                _ => "prepared frame overlay window does not match frame dimensions",
            },
        });
    }
    Ok(())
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
