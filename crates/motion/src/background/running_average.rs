use super::baseline::*;
use super::*;

impl RunningAverageBackground {
    pub fn new(config: RunningAverageBackgroundConfig) -> Self {
        Self {
            config,
            width: 0,
            height: 0,
            frames: 0,
            model: Vec::new(),
        }
    }

    pub fn config(&self) -> RunningAverageBackgroundConfig {
        self.config
    }

    pub fn is_initialized(&self) -> bool {
        self.frames > 0
    }

    pub fn frame_count(&self) -> u64 {
        self.frames
    }

    pub fn dimensions(&self) -> Option<(usize, usize)> {
        self.is_initialized().then_some((self.width, self.height))
    }

    pub fn reset(&mut self) {
        self.width = 0;
        self.height = 0;
        self.frames = 0;
        self.model.clear();
    }

    pub fn confidence_at(&self, x: usize, y: usize, value: u8) -> Option<BackgroundConfidence> {
        let background = *self.model.get(y.checked_mul(self.width)?.checked_add(x)?)?;
        let diff = (f32::from(value) - background).abs();
        Some(BackgroundConfidence {
            value: (1.0 - diff / 255.0).clamp(0.0, 1.0),
        })
    }

    pub fn apply(&mut self, args: RunningAverageBackgroundArgs<'_>) -> EidosResult<()> {
        validate_alpha(
            self.config.alpha,
            "running-average background alpha must be finite and in [0, 1]",
        )?;
        validate_same_dimensions(args.frame, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_no_alias_if_required(args.frame, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source = luma_source(args.frame, self.config.luma_policy)?;
        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "running-average background source luma and destination mask shapes differ",
            });
        }
        if !self.is_initialized() {
            self.initialize(source_rows, &mut dst_rows)?;
            return Ok(());
        }
        if self.width != source_rows.width() || self.height != source_rows.len() {
            return Err(EidosError::IncompatibleFrames {
                reason: "running-average background model dimensions differ from source frame",
            });
        }
        update_model_rows(self.config, source_rows, &mut self.model, &mut dst_rows)?;
        self.frames = self.frames.saturating_add(1);
        Ok(())
    }

    fn initialize(
        &mut self,
        source_rows: LumaRows<'_>,
        dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    ) -> EidosResult<()> {
        self.width = source_rows.width();
        self.height = source_rows.len();
        self.model.clear();
        self.model
            .resize(self.width.saturating_mul(self.height), 0.0);
        let mut result = Ok(());
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            let source_row = match source_rows.row(y) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (x, dst) in dst_row.data().iter_mut().enumerate().take(self.width) {
                match source_row.value(x) {
                    Ok(value) => {
                        self.model[y * self.width + x] = f32::from(value);
                        *dst = 0;
                    }
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        });
        result?;
        self.frames = 1;
        Ok(())
    }
}
