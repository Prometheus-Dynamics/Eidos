use super::kernels::*;
use super::*;

impl BorderClear {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
        }
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        clear_border_components(args.mask, &mut self.scratch)
    }
}

impl Default for BorderClear {
    fn default() -> Self {
        Self::new()
    }
}
