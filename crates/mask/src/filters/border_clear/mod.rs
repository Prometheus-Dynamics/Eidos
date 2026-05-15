use super::baseline::*;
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

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.scratch
            .diagnostics()
            .peak_capacity_bytes
            .saturating_add(self.state.scratch_capacity_bytes())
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
