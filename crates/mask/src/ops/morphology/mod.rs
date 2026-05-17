use super::*;
use crate::ops::baseline::{
    allocate_temp_like, kernel_offsets_into, morphology_gradient_rect3x3, morphology_kernel_single,
    morphology_open_rect3x3_streaming, morphology_rect_separable_single,
    morphology_rect_van_herk_gil_werman_single, morphology_single,
};
impl Morphology {
    pub fn new(config: MorphologyConfig) -> Self {
        Self {
            config,
            temp_a: None,
            temp_b: None,
            row_ring: Vec::new(),
            kernel_offsets: Vec::new(),
            kernel_offsets_source: None,
        }
    }

    pub fn config(&self) -> MorphologyConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.temp_a.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.temp_b.as_ref()))
            .saturating_add(self.row_ring.capacity())
            .saturating_add(
                self.kernel_offsets
                    .capacity()
                    .saturating_mul(std::mem::size_of::<(isize, isize)>()),
            )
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
        self.refresh_kernel_offsets(&config.kernel)?;

        match config.op {
            MorphologyOp::Erode => {
                morphology_kernel_single(args.src, args.dst, &self.kernel_offsets, false)
            }
            MorphologyOp::Dilate => {
                morphology_kernel_single(args.src, args.dst, &self.kernel_offsets, true)
            }
            MorphologyOp::Open => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                morphology_kernel_single(args.src, tmp, &self.kernel_offsets, false)?;
                morphology_kernel_single(tmp, args.dst, &self.kernel_offsets, true)
            }
            MorphologyOp::Close => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                morphology_kernel_single(args.src, tmp, &self.kernel_offsets, true)?;
                morphology_kernel_single(tmp, args.dst, &self.kernel_offsets, false)
            }
            MorphologyOp::Gradient => {
                if matches!(config.kernel, MorphologyKernel::Rect { radius: 1 }) {
                    return morphology_gradient_rect3x3(args.src, args.dst);
                }
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_kernel_single(args.src, eroded, &self.kernel_offsets, false)?;
                morphology_kernel_single(args.src, dilated, &self.kernel_offsets, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: dilated,
                    rhs: eroded,
                    dst: args.dst,
                })
            }
            MorphologyOp::TopHat => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let opened = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_kernel_single(args.src, eroded, &self.kernel_offsets, false)?;
                morphology_kernel_single(eroded, opened, &self.kernel_offsets, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: args.src,
                    rhs: opened,
                    dst: args.dst,
                })
            }
            MorphologyOp::BlackHat => {
                let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                let closed = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_kernel_single(args.src, dilated, &self.kernel_offsets, true)?;
                morphology_kernel_single(dilated, closed, &self.kernel_offsets, false)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: closed,
                    rhs: args.src,
                    dst: args.dst,
                })
            }
        }
    }

    fn refresh_kernel_offsets(&mut self, kernel: &MorphologyKernel) -> EidosResult<()> {
        if self.kernel_offsets_source.as_ref() != Some(kernel) {
            kernel_offsets_into(kernel, &mut self.kernel_offsets)?;
            self.kernel_offsets_source = Some(kernel.clone());
        }
        Ok(())
    }

    pub fn apply(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        match self.config.op {
            MorphologyOp::Erode => {
                if self.config.radius > 1 {
                    let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                    if self.config.radius >= 4 {
                        return morphology_rect_van_herk_gil_werman_single(
                            args.src,
                            tmp,
                            args.dst,
                            self.config.radius,
                            false,
                            &mut self.row_ring,
                        );
                    }
                    return morphology_rect_separable_single(
                        args.src,
                        tmp,
                        args.dst,
                        self.config.radius,
                        false,
                    );
                }
                morphology_single(args.src, args.dst, self.config.radius, false)
            }
            MorphologyOp::Dilate => {
                if self.config.radius > 1 {
                    let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                    if self.config.radius >= 4 {
                        return morphology_rect_van_herk_gil_werman_single(
                            args.src,
                            tmp,
                            args.dst,
                            self.config.radius,
                            true,
                            &mut self.row_ring,
                        );
                    }
                    return morphology_rect_separable_single(
                        args.src,
                        tmp,
                        args.dst,
                        self.config.radius,
                        true,
                    );
                }
                morphology_single(args.src, args.dst, self.config.radius, true)
            }
            MorphologyOp::Open => {
                if self.config.radius == 1 {
                    return morphology_open_rect3x3_streaming(
                        args.src,
                        args.dst,
                        &mut self.row_ring,
                    );
                }
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                morphology_single(args.src, tmp, self.config.radius, false)?;
                morphology_single(tmp, args.dst, self.config.radius, true)
            }
            MorphologyOp::Close => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                morphology_single(args.src, tmp, self.config.radius, true)?;
                morphology_single(tmp, args.dst, self.config.radius, false)
            }
            MorphologyOp::Gradient => {
                if self.config.radius == 1 {
                    return morphology_gradient_rect3x3(args.src, args.dst);
                }
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_single(args.src, eroded, self.config.radius, false)?;
                morphology_single(args.src, dilated, self.config.radius, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: dilated,
                    rhs: eroded,
                    dst: args.dst,
                })
            }
            MorphologyOp::TopHat => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let opened = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_single(args.src, eroded, self.config.radius, false)?;
                morphology_single(eroded, opened, self.config.radius, true)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: args.src,
                    rhs: opened,
                    dst: args.dst,
                })
            }
            MorphologyOp::BlackHat => {
                let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                let closed = reusable_temp_like(&mut self.temp_b, args.src)?;
                morphology_single(args.src, dilated, self.config.radius, true)?;
                morphology_single(dilated, closed, self.config.radius, false)?;
                MaskCombine::new(MaskCombineOp::Subtract).apply(MaskCombineArgs {
                    lhs: closed,
                    rhs: args.src,
                    dst: args.dst,
                })
            }
        }
    }
}

fn reusable_temp_like<'a>(
    slot: &'a mut Option<MaskFrame>,
    src: &MaskFrame,
) -> EidosResult<&'a mut MaskFrame> {
    let needs_alloc = slot
        .as_ref()
        .map(|temp| {
            let src_desc = src.as_frame().descriptor();
            let temp_desc = temp.as_frame().descriptor();
            src_desc.width != temp_desc.width
                || src_desc.height != temp_desc.height
                || src_desc.fourcc != temp_desc.fourcc
        })
        .unwrap_or(true);
    if needs_alloc {
        *slot = Some(allocate_temp_like(src)?);
    }
    Ok(slot.as_mut().expect("morphology temp allocated"))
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
