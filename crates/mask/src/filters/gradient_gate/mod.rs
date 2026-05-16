use super::baseline::*;

impl GradientGate {
    pub fn new(config: GradientGateConfig) -> Self {
        let radius = config.radius;
        Self {
            config,
            gray_mask: None,
            gradient: None,
            morphology: Morphology::new(MorphologyConfig {
                op: MorphologyOp::Gradient,
                radius,
            }),
        }
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.gray_mask.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.gradient.as_ref()))
            .saturating_add(self.morphology.scratch_capacity_bytes())
    }

    pub fn apply(&mut self, args: GradientGateArgs<'_>) -> EidosResult<()> {
        if self.config.radius == 0 || self.config.min_gradient == 0 {
            return Ok(());
        }
        validate_mask_dst(args.mask)?;
        validate_same_dimensions(args.gray, args.mask.as_frame())?;
        validate_writable(args.mask.as_frame_mut())?;
        if self.config.radius == 1 {
            return gate_mask_by_radius1_constant_gradient(args.mask, self.config.min_gradient);
        }
        let gray_mask = reusable_mask_like(args.mask, &mut self.gray_mask)?;
        ThresholdLuma::new(ThresholdConfig { level: 0 }).apply(ThresholdArgs {
            src: args.gray,
            dst: gray_mask,
        })?;
        let gradient = reusable_mask_like(args.mask, &mut self.gradient)?;
        self.morphology.apply(MorphologyArgs {
            src: gray_mask,
            dst: gradient,
        })?;
        gate_mask_by_gradient(args.mask, gradient, self.config.min_gradient)?;
        Ok(())
    }
}

fn reusable_mask_like<'a>(
    src: &MaskFrame,
    slot: &'a mut Option<MaskFrame>,
) -> EidosResult<&'a mut MaskFrame> {
    let src_descriptor = src.as_frame().descriptor();
    let reuse = slot
        .as_ref()
        .map(|mask| {
            let descriptor = mask.as_frame().descriptor();
            descriptor.width == src_descriptor.width
                && descriptor.height == src_descriptor.height
                && descriptor.fourcc == src_descriptor.fourcc
        })
        .unwrap_or(false);
    if !reuse {
        *slot = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: src.as_frame(),
            timestamp: src.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?);
    }
    let mask = slot.as_mut().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "gradient gate work mask was not allocated",
    })?;
    mask.as_frame_mut().meta_mut().timestamp = src.as_frame().meta().timestamp;
    Ok(mask)
}

fn retained_mask_capacity_bytes(mask: Option<&MaskFrame>) -> usize {
    mask.map(|mask| {
        mask.as_frame()
            .planes()
            .into_iter()
            .map(|plane| plane.data().len())
            .sum()
    })
    .unwrap_or(0)
}

fn gate_mask_by_radius1_constant_gradient(
    mask: &mut MaskFrame,
    min_gradient: u8,
) -> EidosResult<()> {
    if min_gradient == 0 {
        return Ok(());
    }
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut mask_rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let height = mask_rows.len();
    mask_rows.for_each_row_mut(|y, mut row| {
        if width < 3 || y == 0 || y + 1 == height {
            return;
        }
        row.data()[1..width - 1].fill(0);
    });
    Ok(())
}
