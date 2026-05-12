use super::baseline::*;
use super::*;

impl HoleFill {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
        }
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        fill_mask_holes(args.mask, &mut self.scratch)
    }
}

impl Default for HoleFill {
    fn default() -> Self {
        Self::new()
    }
}
