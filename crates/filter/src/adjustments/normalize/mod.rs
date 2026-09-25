use super::*;
use crate::adjustments::baseline::{build_stretch_table, min_max_luma};

impl MinMaxNormalize {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<(u8, u8)> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let (min_value, max_value) = min_max_luma(args.frame)?;
        if min_value == max_value || (min_value == 0 && max_value == u8::MAX) {
            return Ok((min_value, max_value));
        }
        let mut table = [0u8; 256];
        build_stretch_table(min_value, max_value, &mut table);
        apply_luma_lut_in_place(args.frame, &table)?;
        Ok((min_value, max_value))
    }
}

impl Default for MinMaxNormalize {
    fn default() -> Self {
        Self::new()
    }
}
