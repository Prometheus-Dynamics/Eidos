use super::baseline::*;
use super::*;

impl SeededFloodFill {
    pub fn new(config: SeededFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> SeededFloodFillConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: SeededFloodFillArgs<'_>) -> EidosResult<u32> {
        seeded_flood_fill(
            args.mask,
            args.seed_x,
            args.seed_y,
            self.config.fill,
            &mut self.scratch,
        )
    }

    pub fn apply_output(
        &mut self,
        mode: FloodFillOutputMode,
        args: FloodFillOutputArgs<'_>,
    ) -> EidosResult<u32> {
        seeded_flood_fill_output(
            args.src,
            args.dst,
            args.seed_x,
            args.seed_y,
            mode,
            &mut self.scratch,
        )
    }
}

impl ToleranceLumaFloodFill {
    pub fn new(config: LumaFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> LumaFloodFillConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: LumaFloodFillArgs<'_>) -> EidosResult<u32> {
        tolerance_luma_flood_fill(
            args.src,
            args.dst,
            args.seed_x,
            args.seed_y,
            self.config,
            &mut self.scratch,
        )
    }
}
