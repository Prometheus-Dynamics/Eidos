use super::*;
pub(super) fn allocate_mask_from_spec(src: &FrameLease, spec: MaskSpec) -> EidosResult<MaskFrame> {
    allocate_mask_like(eidos_frame::AllocateMaskLike {
        src,
        timestamp: spec.timestamp,
        stride_alignment: spec.stride_alignment,
        plane_alignment: spec.plane_alignment,
    })
}

pub(super) fn mask_storage_bytes(mask: &MaskFrame) -> usize {
    mask.as_frame()
        .planes()
        .iter()
        .map(|plane| plane.data().len())
        .sum()
}

pub(super) fn apply_threshold_output<'a, F>(
    args: ThresholdOutputArgs<'a>,
    mut apply: F,
) -> EidosResult<MaskOutputResult<'a>>
where
    F: FnMut(&'a FrameLease, &mut MaskFrame) -> EidosResult<()>,
{
    match args.output {
        MaskOutput::Borrowed(dst) => {
            apply(args.src, dst)?;
            Ok(MaskOutputResult::Borrowed(dst))
        }
        MaskOutput::Alloc(spec) => {
            let mut dst = allocate_mask_from_spec(args.src, spec)?;
            apply(args.src, &mut dst)?;
            Ok(MaskOutputResult::Allocated(dst))
        }
    }
}
