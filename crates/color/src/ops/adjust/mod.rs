use super::*;
impl ColorAdjust {
    pub fn new(config: ColorAdjustConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ColorAdjustConfig {
        self.config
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
        let mut rows = args.frame.visible_rows_mut(0)?;
        adjust_rows(self.config, channels, width, &mut rows)
    }
}
