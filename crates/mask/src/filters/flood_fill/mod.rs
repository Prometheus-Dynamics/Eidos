use super::baseline::*;

impl SeededFloodFill {
    pub fn new(config: SeededFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            diagnostics: FloodFillDiagnostics::default(),
        }
    }

    pub fn config(&self) -> SeededFloodFillConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn diagnostics(&self) -> FloodFillDiagnostics {
        self.diagnostics
    }

    pub fn apply(&mut self, args: SeededFloodFillArgs<'_>) -> EidosResult<u32> {
        let stats = seeded_flood_fill(
            args.mask,
            args.seed_x,
            args.seed_y,
            self.config.fill,
            &mut self.scratch,
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }

    pub fn apply_roi(&mut self, args: SeededFloodFillRoiArgs<'_>) -> EidosResult<u32> {
        let stats = seeded_flood_fill_roi(
            args.mask,
            args.seed_x,
            args.seed_y,
            args.roi,
            self.config.fill,
            &mut self.scratch,
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }

    pub fn apply_output(
        &mut self,
        mode: FloodFillOutputMode,
        args: FloodFillOutputArgs<'_>,
    ) -> EidosResult<u32> {
        let stats = seeded_flood_fill_output(
            args.src,
            args.dst,
            args.seed_x,
            args.seed_y,
            mode,
            &mut self.scratch,
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }
}

impl ToleranceLumaFloodFill {
    pub fn new(config: LumaFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            diagnostics: FloodFillDiagnostics::default(),
        }
    }

    pub fn config(&self) -> LumaFloodFillConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn diagnostics(&self) -> FloodFillDiagnostics {
        self.diagnostics
    }

    pub fn apply(&mut self, args: LumaFloodFillArgs<'_>) -> EidosResult<u32> {
        let stats = tolerance_luma_flood_fill(
            args.src,
            args.dst,
            args.seed_x,
            args.seed_y,
            self.config,
            &mut self.scratch,
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }
}
