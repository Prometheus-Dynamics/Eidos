use super::*;
use crate::adjustments::baseline::{min_max_luma, stretch_luma};

impl MinMaxNormalize {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<(u8, u8)> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let (min_value, max_value) = min_max_luma(args.frame)?;
        if min_value < max_value {
            stretch_luma(args.frame, min_value, max_value)?;
        }
        Ok((min_value, max_value))
    }
}

impl Default for MinMaxNormalize {
    fn default() -> Self {
        Self::new()
    }
}
