use super::*;
use crate::ops::baseline::reconstruct_mask_rows;
impl MorphologicalReconstruction {
    pub fn new(connectivity: crate::Connectivity) -> Self {
        Self {
            connectivity,
            current: Vec::new(),
            queue: Vec::new(),
        }
    }

    pub fn connectivity(&self) -> crate::Connectivity {
        self.connectivity
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.current.capacity().saturating_add(
            self.queue
                .capacity()
                .saturating_mul(std::mem::size_of::<u32>()),
        )
    }

    pub fn apply(&mut self, args: MorphologicalReconstructionArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.marker)?;
        validate_mask_dst(args.mask)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.marker.as_frame(), args.mask.as_frame())?;
        validate_same_dimensions(args.marker.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.marker.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.mask.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        reconstruct_mask_rows(
            args.marker,
            args.mask,
            args.dst,
            self.connectivity,
            &mut self.current,
            &mut self.queue,
        )
    }
}
