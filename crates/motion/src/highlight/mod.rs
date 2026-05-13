use crate::{
    EidosResult, HighlightColor, HighlightMotionArgs, HighlightMotionConfig,
    MotionDrawBlendAlignment, MotionHighlightBlendMode, MotionHighlighter,
};
use eidos_core::EidosError;
use eidos_frame::{
    FrameFormatClass, PackedChannels, validate_mask_dst, validate_same_dimensions,
    validate_writable,
};

impl MotionHighlighter {
    pub fn new(config: HighlightMotionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HighlightMotionConfig {
        self.config
    }

    pub fn apply(&mut self, args: HighlightMotionArgs<'_>) -> EidosResult<()> {
        self.apply_with_blend(args, MotionHighlightBlendMode::Replace)
    }

    pub fn apply_with_blend(
        &mut self,
        args: HighlightMotionArgs<'_>,
        blend: MotionHighlightBlendMode,
    ) -> EidosResult<()> {
        validate_same_dimensions(args.mask.as_frame(), args.frame)?;
        validate_mask_dst(args.mask)?;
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
        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let mut frame_rows = args.frame.visible_rows_mut(0)?;
        let mut result = Ok(());
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            let Some(mask_row) = mask_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "motion highlight mask row is outside frame data",
                });
                return;
            };
            if blend == MotionHighlightBlendMode::Replace {
                eidos_frame::mask_highlight_replace_packed_row(
                    channels,
                    width,
                    mask_row.data(),
                    row.data(),
                    self.config.color.r,
                    self.config.color.g,
                    self.config.color.b,
                );
                return;
            }
            for x in 0..width {
                if mask_row.data()[x] == 0 {
                    continue;
                }
                let start = match x.checked_mul(bpp) {
                    Some(start) => start,
                    None => {
                        result = Err(EidosError::InvalidFrameDescriptor {
                            reason: "motion highlight pixel offset overflowed",
                        });
                        return;
                    }
                };
                let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "motion highlight pixel is outside row data",
                    });
                    return;
                };
                write_highlight(pixel, channels, self.config.color, blend);
            }
        });
        result
    }
}

pub fn draw_blend_alignment() -> MotionDrawBlendAlignment {
    MotionDrawBlendAlignment {
        replace: MotionHighlightBlendMode::Replace,
        source_over: MotionHighlightBlendMode::SourceOver,
        additive: MotionHighlightBlendMode::Additive,
    }
}

fn write_highlight(
    pixel: &mut [u8],
    channels: PackedChannels,
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) {
    let current = eidos_frame::read_rgba8(pixel, channels);
    let color = match blend {
        MotionHighlightBlendMode::Replace => eidos_core::Rgba8 {
            r: color.r,
            g: color.g,
            b: color.b,
            a: current.a,
        },
        MotionHighlightBlendMode::SourceOver => eidos_core::Rgba8 {
            r: ((u16::from(color.r) + u16::from(current.r)) / 2) as u8,
            g: ((u16::from(color.g) + u16::from(current.g)) / 2) as u8,
            b: ((u16::from(color.b) + u16::from(current.b)) / 2) as u8,
            a: current.a,
        },
        MotionHighlightBlendMode::Additive => eidos_core::Rgba8 {
            r: current.r.saturating_add(color.r),
            g: current.g.saturating_add(color.g),
            b: current.b.saturating_add(color.b),
            a: current.a,
        },
    };
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            pixel[0] = color.r;
            pixel[1] = color.g;
            pixel[2] = color.b;
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            pixel[0] = color.b;
            pixel[1] = color.g;
            pixel[2] = color.r;
        }
    }
}
