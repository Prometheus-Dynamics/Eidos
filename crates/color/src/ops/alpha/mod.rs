use super::*;
use crate::ops::baseline::alpha_rows;
impl AlphaPremultiply {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        alpha_rows(args.frame, true)
    }
}

impl AlphaUnpremultiply {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        alpha_rows(args.frame, false)
    }
}
