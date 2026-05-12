use super::baseline::*;
use super::*;
use crate::types::BorderClearState;

impl RemoveSmallNoise {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
        }
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_noise(
            args.mask,
            self.config,
            &mut self.components,
            &mut self.selected_labels,
        )
    }
}

impl RemoveSmallHoles {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            border_state: BorderClearState::default(),
            background: None,
            components: ConnectedComponents::new(),
            selected_labels: Vec::new(),
        }
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_holes(
            args.mask,
            self.config,
            &mut self.scratch,
            &mut self.border_state,
            &mut self.background,
            &mut self.components,
            &mut self.selected_labels,
        )
    }
}
