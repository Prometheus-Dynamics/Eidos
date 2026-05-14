pub(crate) use crate::pixels::write_pixel;
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, Rgba8,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{
    FrameFormatClass, additive_packed4_row, mask_apply_rgba_additive_packed_row,
    mask_apply_rgba_replace_packed_row, mask_apply_rgba_source_over_packed_row,
    packed_color_source, source_over_packed4_row, validate_writable,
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

#[derive(Clone, Copy)]
struct PackedLayout {
    bpp: usize,
    r: usize,
    g: usize,
    b: usize,
    a: Option<usize>,
}

fn packed_layout(channels: eidos_frame::PackedChannels) -> PackedLayout {
    match channels {
        eidos_frame::PackedChannels::Rgb => PackedLayout {
            bpp: 3,
            r: 0,
            g: 1,
            b: 2,
            a: None,
        },
        eidos_frame::PackedChannels::Bgr => PackedLayout {
            bpp: 3,
            r: 2,
            g: 1,
            b: 0,
            a: None,
        },
        eidos_frame::PackedChannels::Rgba => PackedLayout {
            bpp: 4,
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
        },
        eidos_frame::PackedChannels::Bgra => PackedLayout {
            bpp: 4,
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
        },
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
    if blend == BlendMode::SourceOver
        && source_over_packed4_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(());
    }
    if blend == BlendMode::Additive
        && additive_packed4_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(());
    }

    let src_layout = packed_layout(src_channels);
    let dst_layout = packed_layout(dst_channels);
    let src_len = checked_row_len(width, src_layout.bpp, "frame overlay source row byte count")?;
    let dst_len = checked_row_len(
        width,
        dst_layout.bpp,
        "frame overlay destination row byte count",
    )?;
    let src = src
        .get(..src_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "frame overlay source row is shorter than visible width",
        })?;
    let dst = dst
        .get_mut(..dst_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "frame overlay destination row is shorter than visible width",
        })?;

    if src_channels == dst_channels
        && (blend == BlendMode::Replace
            || (blend == BlendMode::SourceOver && src_layout.a.is_none()))
    {
        dst.copy_from_slice(src);
        return Ok(());
    }
    if src_channels == dst_channels && blend == BlendMode::Additive && src_layout.a.is_none() {
        additive_same_layout_opaque_row(src, dst);
        return Ok(());
    }

    match blend {
        BlendMode::Replace => replace_overlay_row(src_layout, dst_layout, width, src, dst),
        BlendMode::SourceOver => source_over_overlay_row(src_layout, dst_layout, width, src, dst),
        BlendMode::Additive => additive_overlay_row(src_layout, dst_layout, width, src, dst),
    }
    Ok(())
}

fn checked_row_len(width: usize, bpp: usize, reason: &'static str) -> EidosResult<usize> {
    width
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor { reason })
}

fn replace_overlay_row(
    src_layout: PackedLayout,
    dst_layout: PackedLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        dst[dst_offset + dst_layout.r] = src[src_offset + src_layout.r];
        dst[dst_offset + dst_layout.g] = src[src_offset + src_layout.g];
        dst[dst_offset + dst_layout.b] = src[src_offset + src_layout.b];
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = src_layout
                .a
                .map(|src_a| src[src_offset + src_a])
                .unwrap_or(255);
        }
    }
}

fn additive_same_layout_opaque_row(src: &[u8], dst: &mut [u8]) {
    for (dst, src) in dst.iter_mut().zip(src.iter().copied()) {
        *dst = dst.saturating_add(src);
    }
}

fn source_over_overlay_row(
    src_layout: PackedLayout,
    dst_layout: PackedLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        let alpha = src_layout
            .a
            .map(|src_a| src[src_offset + src_a])
            .unwrap_or(255);
        if alpha == 255 {
            dst[dst_offset + dst_layout.r] = src[src_offset + src_layout.r];
            dst[dst_offset + dst_layout.g] = src[src_offset + src_layout.g];
            dst[dst_offset + dst_layout.b] = src[src_offset + src_layout.b];
        } else {
            let alpha = alpha as u16;
            let inv = 255u16.saturating_sub(alpha);
            dst[dst_offset + dst_layout.r] = (((src[src_offset + src_layout.r] as u16 * alpha)
                + (dst[dst_offset + dst_layout.r] as u16 * inv)
                + 127)
                / 255) as u8;
            dst[dst_offset + dst_layout.g] = (((src[src_offset + src_layout.g] as u16 * alpha)
                + (dst[dst_offset + dst_layout.g] as u16 * inv)
                + 127)
                / 255) as u8;
            dst[dst_offset + dst_layout.b] = (((src[src_offset + src_layout.b] as u16 * alpha)
                + (dst[dst_offset + dst_layout.b] as u16 * inv)
                + 127)
                / 255) as u8;
        }
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = 255;
        }
    }
}

fn additive_overlay_row(
    src_layout: PackedLayout,
    dst_layout: PackedLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        let alpha = src_layout
            .a
            .map(|src_a| src[src_offset + src_a])
            .unwrap_or(255) as u16;
        dst[dst_offset + dst_layout.r] = dst[dst_offset + dst_layout.r]
            .saturating_add(((src[src_offset + src_layout.r] as u16 * alpha + 127) / 255) as u8);
        dst[dst_offset + dst_layout.g] = dst[dst_offset + dst_layout.g]
            .saturating_add(((src[src_offset + src_layout.g] as u16 * alpha + 127) / 255) as u8);
        dst[dst_offset + dst_layout.b] = dst[dst_offset + dst_layout.b]
            .saturating_add(((src[src_offset + src_layout.b] as u16 * alpha + 127) / 255) as u8);
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = 255;
        }
    }
}
