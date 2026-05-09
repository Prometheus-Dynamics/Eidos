use super::*;
use crate::ops::kernels::{
    allocate_temp_like, morphology_gradient_rect3x3, morphology_kernel_single, morphology_single,
};
impl Morphology {
    pub fn new(config: MorphologyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> MorphologyConfig {
        self.config
    }

    pub fn apply_kernel(
        &mut self,
        args: MorphologyArgs<'_>,
        config: &MorphologyKernelConfig,
    ) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        match config.op {
            MorphologyOp::Erode => {
                morphology_kernel_single(args.src, args.dst, &config.kernel, false)
            }
            MorphologyOp::Dilate => {
                morphology_kernel_single(args.src, args.dst, &config.kernel, true)
            }
            MorphologyOp::Open => {
                let mut tmp = allocate_temp_like(args.src)?;
                morphology_kernel_single(args.src, &mut tmp, &config.kernel, false)?;
                morphology_kernel_single(&tmp, args.dst, &config.kernel, true)
            }
            MorphologyOp::Close => {
                let mut tmp = allocate_temp_like(args.src)?;
                morphology_kernel_single(args.src, &mut tmp, &config.kernel, true)?;
                morphology_kernel_single(&tmp, args.dst, &config.kernel, false)
            }
            MorphologyOp::Gradient => {
                if matches!(config.kernel, MorphologyKernel::Rect { radius: 1 }) {
                    return morphology_gradient_rect3x3(args.src, args.dst);
                }
                let mut eroded = allocate_temp_like(args.src)?;
                let mut dilated = allocate_temp_like(args.src)?;
                morphology_kernel_single(args.src, &mut eroded, &config.kernel, false)?;
                morphology_kernel_single(args.src, &mut dilated, &config.kernel, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: &dilated,
                    rhs: &eroded,
                    dst: args.dst,
                })
            }
            MorphologyOp::TopHat => {
                let mut eroded = allocate_temp_like(args.src)?;
                let mut opened = allocate_temp_like(args.src)?;
                morphology_kernel_single(args.src, &mut eroded, &config.kernel, false)?;
                morphology_kernel_single(&eroded, &mut opened, &config.kernel, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: args.src,
                    rhs: &opened,
                    dst: args.dst,
                })
            }
            MorphologyOp::BlackHat => {
                let mut dilated = allocate_temp_like(args.src)?;
                let mut closed = allocate_temp_like(args.src)?;
                morphology_kernel_single(args.src, &mut dilated, &config.kernel, true)?;
                morphology_kernel_single(&dilated, &mut closed, &config.kernel, false)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: &closed,
                    rhs: args.src,
                    dst: args.dst,
                })
            }
        }
    }

    pub fn apply(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        match self.config.op {
            MorphologyOp::Erode => morphology_single(args.src, args.dst, self.config.radius, false),
            MorphologyOp::Dilate => morphology_single(args.src, args.dst, self.config.radius, true),
            MorphologyOp::Open => {
                let mut tmp = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                morphology_single(args.src, &mut tmp, self.config.radius, false)?;
                morphology_single(&tmp, args.dst, self.config.radius, true)
            }
            MorphologyOp::Close => {
                let mut tmp = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                morphology_single(args.src, &mut tmp, self.config.radius, true)?;
                morphology_single(&tmp, args.dst, self.config.radius, false)
            }
            MorphologyOp::Gradient => {
                if self.config.radius == 1 {
                    return morphology_gradient_rect3x3(args.src, args.dst);
                }
                let mut eroded = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                let mut dilated = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                morphology_single(args.src, &mut eroded, self.config.radius, false)?;
                morphology_single(args.src, &mut dilated, self.config.radius, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: &dilated,
                    rhs: &eroded,
                    dst: args.dst,
                })
            }
            MorphologyOp::TopHat => {
                let mut opened = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                Morphology::new(MorphologyConfig {
                    op: MorphologyOp::Open,
                    radius: self.config.radius,
                })
                .apply(MorphologyArgs {
                    src: args.src,
                    dst: &mut opened,
                })?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: args.src,
                    rhs: &opened,
                    dst: args.dst,
                })
            }
            MorphologyOp::BlackHat => {
                let mut closed = allocate_mask_like(eidos_frame::AllocateMaskLike {
                    src: args.src.as_frame(),
                    timestamp: args.src.as_frame().meta().timestamp,
                    stride_alignment: None,
                    plane_alignment: None,
                })?;
                Morphology::new(MorphologyConfig {
                    op: MorphologyOp::Close,
                    radius: self.config.radius,
                })
                .apply(MorphologyArgs {
                    src: args.src,
                    dst: &mut closed,
                })?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: &closed,
                    rhs: args.src,
                    dst: args.dst,
                })
            }
        }
    }
}
