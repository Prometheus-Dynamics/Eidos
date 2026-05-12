use super::*;
use crate::adjustments::baseline::stretch_luma;

impl ContrastStretch {
    pub fn new(config: ContrastStretchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ContrastStretchConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        if self.config.low >= self.config.high {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contrast stretch low must be less than high",
            });
        }
        stretch_luma(args.frame, self.config.low, self.config.high)
    }
}
