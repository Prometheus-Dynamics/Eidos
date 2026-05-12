use super::baseline::*;
use super::*;
use crate::types::BorderClearState;

impl BorderClear {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
            state: BorderClearState::default(),
        }
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        clear_border_components(args.mask, &mut self.scratch, &mut self.state)
    }
}

impl Default for BorderClear {
    fn default() -> Self {
        Self::new()
    }
}
