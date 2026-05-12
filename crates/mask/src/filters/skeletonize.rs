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
        const DEFAULT_BOUNDED_EROSION_START: usize = 32;
        const SPARSE_BOUNDED_EROSION_START: usize = 1;

        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        zero_mask(args.dst)?;
        ensure_reusable_mask_like(args.src, &mut self.eroded)?;
        copy_mask(args.src, self.eroded.as_mut().expect("eroded"))?;
        self.opened = None;
        ensure_reusable_mask_like(args.src, &mut self.next)?;
        zero_mask(self.next.as_mut().expect("next"))?;
        let mut current_bounds = mask_foreground_bounds(self.eroded.as_ref().expect("eroded"))?;
        let frame_pixels = args
            .src
            .as_frame()
            .descriptor()
            .width
            .saturating_mul(args.src.as_frame().descriptor().height);
        let frame_pixels = usize::try_from(frame_pixels).unwrap_or(usize::MAX);
        let bounded_erosion_start = current_bounds
            .filter(|bounds| bounds.area().saturating_mul(2) < frame_pixels)
            .map(|_| SPARSE_BOUNDED_EROSION_START)
            .unwrap_or(DEFAULT_BOUNDED_EROSION_START);
        let mut next_dirty_bounds = None;
        let mut iteration = 0usize;
        while let Some(mut bounds) = current_bounds {
            let eroded = self.eroded.as_ref().expect("eroded");
            let next = self.next.as_mut().expect("next");
            if iteration == bounded_erosion_start {
                current_bounds = mask_foreground_bounds(eroded)?;
                let Some(refreshed_bounds) = current_bounds else {
                    break;
                };
                bounds = refreshed_bounds;
            }
            if iteration < bounded_erosion_start {
                current_bounds =
                    skeleton_erode_rect3x3_full_has_any(eroded, next)?.then_some(bounds);
                skeleton_accumulate_eroded_minus_dilated_full(args.dst, eroded, next)?;
            } else {
                current_bounds =
                    skeleton_erode_rect3x3_bounded(eroded, next, bounds, next_dirty_bounds)?;
                skeleton_accumulate_eroded_minus_dilated_bounded(args.dst, eroded, next, bounds)?;
            }
            std::mem::swap(&mut self.eroded, &mut self.next);
            next_dirty_bounds = Some(bounds);
            iteration += 1;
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

fn ensure_reusable_mask_like(src: &MaskFrame, slot: &mut Option<MaskFrame>) -> EidosResult<()> {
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
    if let Some(mask) = slot.as_mut() {
        mask.as_frame_mut().meta_mut().timestamp = src.as_frame().meta().timestamp;
    }
    Ok(())
}

impl Default for Skeletonize {
    fn default() -> Self {
        Self::new()
    }
}
