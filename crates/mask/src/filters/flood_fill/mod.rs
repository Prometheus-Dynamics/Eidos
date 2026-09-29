use super::baseline::*;
use crate::telemetry::{luma_to_mask_paths, luma_to_mask_run, mask_run, pixel_count};

impl SeededFloodFill {
    pub fn new(config: SeededFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            diagnostics: FloodFillDiagnostics::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSeededFloodFill),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SEEDED_FLOOD_FILL_PATHS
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
        let descriptor = args.mask.as_frame().descriptor();
        let (fill, scratch) = (self.config.fill, &mut self.scratch);
        let stats = self.metrics.measure_noted(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let stats = seeded_flood_fill(args.mask, args.seed_x, args.seed_y, fill, scratch)?;
                Ok((
                    stats,
                    seeded_flood_fill_run(descriptor.width, descriptor.height),
                ))
            },
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }

    pub fn apply_roi(&mut self, args: SeededFloodFillRoiArgs<'_>) -> EidosResult<u32> {
        let descriptor = args.mask.as_frame().descriptor();
        let (fill, scratch) = (self.config.fill, &mut self.scratch);
        let stats = self.metrics.measure_noted(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let stats = seeded_flood_fill_roi(
                    args.mask,
                    args.seed_x,
                    args.seed_y,
                    args.roi,
                    fill,
                    scratch,
                )?;
                Ok((
                    stats,
                    seeded_flood_fill_run(args.roi.width, args.roi.height),
                ))
            },
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }

    pub fn apply_output(
        &mut self,
        mode: FloodFillOutputMode,
        args: FloodFillOutputArgs<'_>,
    ) -> EidosResult<u32> {
        let descriptor = args.src.as_frame().descriptor();
        let scratch = &mut self.scratch;
        let stats = self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                let stats = seeded_flood_fill_output(
                    args.src,
                    args.dst,
                    args.seed_x,
                    args.seed_y,
                    mode,
                    scratch,
                )?;
                Ok((
                    stats,
                    seeded_flood_fill_run(descriptor.width, descriptor.height),
                ))
            },
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }
}

eidos_core::impl_cv_instrumented_op!(SeededFloodFill, CvOperationId::MaskSeededFloodFill);

const SEEDED_FLOOD_FILL_PATHS: &[CvPathDeclaration] =
    &in_place_mask_paths(CvOperationId::MaskSeededFloodFill);

/// Seeded fills walk spans with scalar (SWAR) marking and filling.
fn seeded_flood_fill_run(width: u32, height: u32) -> CvRun {
    let pixels = pixel_count(width, height);
    mask_run(CvBackendKind::ScalarSpecialized, pixels, pixels)
}

impl ToleranceLumaFloodFill {
    pub fn new(config: LumaFloodFillConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            diagnostics: FloodFillDiagnostics::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskToleranceLumaFloodFill),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        TOLERANCE_LUMA_FLOOD_FILL_PATHS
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
        let descriptor = args.src.descriptor();
        let (config, scratch) = (self.config, &mut self.scratch);
        let stats = self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                let stats = tolerance_luma_flood_fill(
                    args.src,
                    args.dst,
                    args.seed_x,
                    args.seed_y,
                    config,
                    scratch,
                )?;
                // Scalar breadth-first fill reading luma per pixel (packed
                // and YUYV luma is derived on the fly).
                let run = luma_to_mask_run(
                    descriptor.fourcc,
                    descriptor.width,
                    descriptor.height,
                    CvBackendKind::ScalarSpecialized,
                );
                Ok((stats, run))
            },
        )?;
        self.diagnostics = stats.into();
        Ok(stats.filled_pixels)
    }
}

eidos_core::impl_cv_instrumented_op!(
    ToleranceLumaFloodFill,
    CvOperationId::MaskToleranceLumaFloodFill
);

const TOLERANCE_LUMA_FLOOD_FILL_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskToleranceLumaFloodFill);
