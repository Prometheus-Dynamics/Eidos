use super::kernels::*;
use super::*;

impl Skeletonize {
    pub fn new() -> Self {
        Self::with_config(SkeletonizeConfig::default())
    }

    pub fn with_config(config: SkeletonizeConfig) -> Self {
        Self {
            config,
            eroded: None,
            opened: None,
            next: None,
            zhang_suen_current: Vec::new(),
            zhang_suen_marks: Vec::new(),
        }
    }

    pub fn config(&self) -> SkeletonizeConfig {
        self.config
    }

    pub fn algorithm(&self) -> SkeletonizeAlgorithm {
        self.config.algorithm
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        mask_storage_bytes(self.eroded.as_ref())
            .saturating_add(mask_storage_bytes(self.opened.as_ref()))
            .saturating_add(mask_storage_bytes(self.next.as_ref()))
            .saturating_add(self.zhang_suen_current.capacity())
            .saturating_add(
                self.zhang_suen_marks
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
    }

    pub fn apply(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        match self.config.algorithm {
            SkeletonizeAlgorithm::IterativeMorphology => self.apply_iterative_morphology(args),
            SkeletonizeAlgorithm::ZhangSuenThinning => self.apply_zhang_suen(args),
        }
    }

    fn apply_iterative_morphology(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        zero_mask(args.dst)?;
        self.eroded = Some(clone_mask(args.src)?);
        self.opened = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: args.src.as_frame(),
            timestamp: args.src.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?);
        self.next = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: args.src.as_frame(),
            timestamp: args.src.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?);
        while self
            .eroded
            .as_ref()
            .is_some_and(|mask| mask_has_any(mask).unwrap_or(false))
        {
            let eroded = self.eroded.as_ref().expect("eroded");
            let opened = self.opened.as_mut().expect("opened");
            let next = self.next.as_mut().expect("next");
            Morphology::new(MorphologyConfig {
                op: MorphologyOp::Open,
                radius: 1,
            })
            .apply(MorphologyArgs {
                src: eroded,
                dst: opened,
            })?;
            skeleton_accumulate(args.dst, eroded, opened)?;
            Morphology::new(MorphologyConfig {
                op: MorphologyOp::Erode,
                radius: 1,
            })
            .apply(MorphologyArgs {
                src: eroded,
                dst: next,
            })?;
            std::mem::swap(&mut self.eroded, &mut self.next);
        }
        Ok(())
    }

    fn apply_zhang_suen(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        zhang_suen_thinning(
            args.src,
            args.dst,
            &mut self.zhang_suen_current,
            &mut self.zhang_suen_marks,
        )
    }
}

fn mask_storage_bytes(mask: Option<&MaskFrame>) -> usize {
    mask.and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().len())
        .unwrap_or(0)
}

impl Default for Skeletonize {
    fn default() -> Self {
        Self::new()
    }
}
