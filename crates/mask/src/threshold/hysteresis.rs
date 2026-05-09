use super::*;
use crate::threshold::kernels::hysteresis_threshold_rows;
use crate::threshold::output::apply_threshold_output;
impl HysteresisThreshold {
    pub fn new(config: HysteresisThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> HysteresisThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "hysteresis threshold source luma shape and destination mask shape differ",
            });
        }
        hysteresis_threshold_rows(self.config, source_rows, &mut dst_rows, &mut self.scratch)
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}
