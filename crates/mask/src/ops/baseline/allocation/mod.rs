pub(crate) use super::*;
pub(crate) fn allocate_temp_like(src: &MaskFrame) -> EidosResult<MaskFrame> {
    allocate_mask_like(eidos_frame::AllocateMaskLike {
        src: src.as_frame(),
        timestamp: src.as_frame().meta().timestamp,
        stride_alignment: None,
        plane_alignment: None,
    })
}
