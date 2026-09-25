use super::*;
use crate::adjustments::baseline::{build_stretch_table, derive_exact_u8_stretch_affine};

impl ContrastStretch {
    pub fn new(config: ContrastStretchConfig) -> Self {
        let mut table = [0u8; 256];
        build_stretch_table(config.low, config.high, &mut table);
        let exact_affine = config
            .high
            .checked_sub(config.low)
            .and_then(derive_exact_u8_stretch_affine);
        Self {
            config,
            table,
            exact_affine,
        }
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
        if self.config.low == 0 && self.config.high == u8::MAX {
            return Ok(());
        }
        if let Some(affine) = self.exact_affine {
            let range = self.config.high - self.config.low;
            apply_luma_exact_stretch_affine_in_place(args.frame, self.config.low, range, affine)
                .map(|_| ())
        } else {
            apply_luma_lut_in_place(args.frame, &self.table).map(|_| ())
        }
    }
}
