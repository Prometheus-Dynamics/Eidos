use super::*;
use crate::telemetry::luma_to_mask_paths;
use crate::threshold::baseline::hysteresis_threshold_rows;
use crate::threshold::output::apply_threshold_output;
impl HysteresisThreshold {
    pub fn new(config: HysteresisThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            diagnostics: HysteresisThresholdDiagnostics::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskHysteresisThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskHysteresisThreshold);
        PATHS
    }

    pub fn config(&self) -> HysteresisThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn diagnostics(&self) -> HysteresisThresholdDiagnostics {
        self.diagnostics
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let Self {
            config,
            scratch,
            diagnostics,
            metrics,
        } = self;
        measure_luma_threshold(
            metrics,
            args.src.frame_ref(),
            dst_format,
            full_region(args.src.frame_ref()),
            || {
                let source = luma_source(args.src, LumaPolicy::PreferNative)?;
                validate_same_dimensions(args.src, args.dst.as_frame())?;
                validate_mask_dst(args.dst)?;
                validate_no_alias_if_required(args.src, args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;

                let source_rows = source.rows()?;
                {
                    let dst_rows = args.dst.as_frame().visible_rows(0)?;
                    if source_rows.len() != dst_rows.len()
                        || source_rows.width() != dst_rows.row_bytes()
                    {
                        return Err(EidosError::IncompatibleFrames {
                            reason: "hysteresis threshold source luma shape and destination mask shape differ",
                        });
                    }
                }
                *diagnostics = hysteresis_threshold_rows(*config, source_rows, args.dst, scratch)?;
                Ok(())
            },
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

eidos_core::impl_cv_instrumented_op!(HysteresisThreshold, CvOperationId::MaskHysteresisThreshold);
