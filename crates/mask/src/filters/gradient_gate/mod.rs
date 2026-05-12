use super::baseline::*;
use super::*;

impl GradientGate {
    pub fn new(config: GradientGateConfig) -> Self {
        Self {
            config,
            gradient: None,
        }
    }

    pub fn apply(&mut self, args: GradientGateArgs<'_>) -> EidosResult<()> {
        if self.config.radius == 0 || self.config.min_gradient == 0 {
            return Ok(());
        }
        validate_mask_dst(args.mask)?;
        validate_same_dimensions(args.gray, args.mask.as_frame())?;
        validate_writable(args.mask.as_frame_mut())?;
        let mut gray_mask = allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: args.mask.as_frame(),
            timestamp: args.mask.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?;
        ThresholdLuma::new(ThresholdConfig { level: 0 }).apply(ThresholdArgs {
            src: args.gray,
            dst: &mut gray_mask,
        })?;
        let mut gradient = allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: args.mask.as_frame(),
            timestamp: args.mask.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?;
        Morphology::new(MorphologyConfig {
            op: MorphologyOp::Gradient,
            radius: self.config.radius,
        })
        .apply(MorphologyArgs {
            src: &gray_mask,
            dst: &mut gradient,
        })?;
        gate_mask_by_gradient(args.mask, &gradient, self.config.min_gradient)?;
        self.gradient = Some(gradient);
        Ok(())
    }
}
