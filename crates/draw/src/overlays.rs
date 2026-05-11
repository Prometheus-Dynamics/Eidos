use crate::pixels::{read_pixel, write_pixel};
use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, Rgba8,
};
use eidos_core::{EidosError, FourCc};
use eidos_frame::{FrameFormatClass, packed_color_source, validate_writable};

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
        let mut dst_rows = args.dst.visible_rows_mut(0)?;
        if self.config.blend == BlendMode::Replace && src_channels == dst_channels {
            let visible_bytes = width.saturating_mul(dst_bpp);
            let src_visible_rows = src.visible_rows(0)?;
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

impl HeatMapDrawer {
    pub fn new(style: HeatMapStyle, config: DrawConfig) -> Self {
        Self { style, config }
    }

    pub fn style(&self) -> HeatMapStyle {
        self.style
    }

    pub fn color_for_value(&self, value: u8) -> Rgba8 {
        heatmap_color(value, self.style)
    }

    pub fn apply(&mut self, args: HeatMapDrawArgs<'_>) -> EidosResult<()> {
        eidos_frame::validate_same_dimensions(args.heatmap.as_frame(), args.frame)?;
        let heatmap = args.heatmap.as_frame();
        if !matches!(heatmap.descriptor().fourcc, FourCc::R8 | FourCc::GREY) {
            return Err(EidosError::UnsupportedFormat {
                fourcc: heatmap.descriptor().fourcc,
            });
        }
        let channels = match validate_writable(args.frame)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        let width = args.frame.descriptor().width as usize;
        let bpp = channels.bytes_per_pixel();
        let heat_rows = heatmap.visible_rows(0)?;
        let mut frame_rows = args.frame.visible_rows_mut(0)?;
        let mut result = Ok(());
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            let Some(heat_row) = heat_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization row is outside heatmap data",
                });
                return;
            };
            for x in 0..width {
                let Some(value) = heat_row.data().get(x).copied() else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "heatmap visualization pixel is outside heatmap data",
                    });
                    return;
                };
                let start = x * bpp;
                let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "heatmap visualization pixel is outside frame data",
                    });
                    return;
                };
                write_pixel(
                    pixel,
                    channels,
                    heatmap_color(value, self.style),
                    self.config.blend,
                );
            }
        });
        result
    }
}

impl LabelMapDrawer {
    pub fn new(style: LabelMapStyle, config: DrawConfig) -> Self {
        Self { style, config }
    }

    pub fn style(&self) -> LabelMapStyle {
        self.style
    }

    pub fn color_for_label(&self, label: u32) -> Option<Rgba8> {
        label_color(label, self.style)
    }

    pub fn apply(&mut self, args: LabelMapDrawArgs<'_>) -> EidosResult<()> {
        if args.labels.width != args.frame.descriptor().width
            || args.labels.height != args.frame.descriptor().height
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "label map dimensions differ from destination frame",
            });
        }
        let expected_len = (args.labels.width as usize).saturating_mul(args.labels.height as usize);
        if args.labels.labels.len() < expected_len {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "label map data is shorter than dimensions",
            });
        }
        let channels = match validate_writable(args.frame)?.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        let width = args.labels.width as usize;
        let bpp = channels.bytes_per_pixel();
        let mut frame_rows = args.frame.visible_rows_mut(0)?;
        let mut result = Ok(());
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            let label_row_start = y * width;
            for x in 0..width {
                let label = args.labels.labels[label_row_start + x];
                let Some(color) = label_color(label, self.style) else {
                    continue;
                };
                let start = x * bpp;
                let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "label map visualization pixel is outside frame data",
                    });
                    return;
                };
                write_pixel(pixel, channels, color, self.config.blend);
            }
        });
        result
    }
}

fn heatmap_color(value: u8, style: HeatMapStyle) -> Rgba8 {
    let min = style.min_value;
    let max = style.max_value.max(min.saturating_add(1));
    let normalized = value.saturating_sub(min) as u16 * 255 / max.saturating_sub(min) as u16;
    let v = normalized as u8;
    match style.color_map {
        HeatMapColorMap::Grayscale => Rgba8 {
            r: v,
            g: v,
            b: v,
            a: style.alpha,
        },
        HeatMapColorMap::BlueRed => Rgba8 {
            r: v,
            g: 0,
            b: 255_u8.saturating_sub(v),
            a: style.alpha,
        },
    }
}

fn label_color(label: u32, style: LabelMapStyle) -> Option<Rgba8> {
    if label == 0 {
        return style.background;
    }
    let mut value = label.wrapping_mul(0x9E37_79B9);
    value ^= value >> 16;
    let r = ((value >> 16) & 0xFF) as u8;
    let g = ((value >> 8) & 0xFF) as u8;
    let b = (value & 0xFF) as u8;
    Some(Rgba8 {
        r: r.max(32),
        g: g.max(32),
        b: b.max(32),
        a: style.alpha,
    })
}
