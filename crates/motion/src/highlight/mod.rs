use crate::{
    EidosResult, HighlightMotionArgs, HighlightMotionConfig, MotionDrawBlendAlignment,
    MotionHighlightBlendMode, MotionHighlighter,
};
use eidos_core::EidosError;
use eidos_frame::{
    FrameFormatClass, validate_mask_dst, validate_same_dimensions, validate_writable,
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
            let color = self.config.color;
            match blend {
                MotionHighlightBlendMode::Replace => {
                    eidos_frame::mask_highlight_replace_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        color.r,
                        color.g,
                        color.b,
                    );
                }
                MotionHighlightBlendMode::SourceOver => {
                    eidos_frame::mask_highlight_average_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        color.r,
                        color.g,
                        color.b,
                    );
                }
                MotionHighlightBlendMode::Additive => {
                    eidos_frame::mask_highlight_additive_packed_row(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        color.r,
                        color.g,
                        color.b,
                    );
                }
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
