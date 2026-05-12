pub(crate) use super::*;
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

pub(crate) fn heatmap_color(value: u8, style: HeatMapStyle) -> Rgba8 {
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

pub(crate) fn label_color(label: u32, style: LabelMapStyle) -> Option<Rgba8> {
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
