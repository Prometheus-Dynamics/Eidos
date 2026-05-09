use super::kernels::*;
use super::*;

impl RemoveSmallNoise {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_noise(args.mask, self.config)
    }
}

impl RemoveSmallHoles {
    pub fn new(config: AreaCleanupConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> AreaCleanupConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        remove_small_holes(args.mask, self.config, &mut self.scratch)
    }
}
