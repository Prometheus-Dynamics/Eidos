use crate::{
    ColorSpace, EidosResult, FourCc, FrameLease, FrameMutability, FrameResidency, MaskFrame,
    MediaFormat,
};

#[derive(Clone, Copy)]
pub struct AllocateMaskLike<'a> {
    pub src: &'a FrameLease,
    pub timestamp: u64,
    pub stride_alignment: Option<usize>,
    pub plane_alignment: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct AllocateFrameLike<'a> {
    pub src: &'a FrameLease,
    pub fourcc: FourCc,
    pub color_space: Option<ColorSpace>,
    pub timestamp: u64,
    pub stride_alignment: Option<usize>,
    pub plane_alignment: Option<usize>,
}

pub fn allocate_mask_like(args: AllocateMaskLike<'_>) -> EidosResult<MaskFrame> {
    let src_format = args.src.meta().format;
    let format = MediaFormat::new(FourCc::R8, src_format.resolution, ColorSpace::Unknown);
    let frame = FrameLease::allocate(eidos_core::FrameAllocation {
        format,
        timestamp: args.timestamp,
        mutability: FrameMutability::Mutable,
        residency: FrameResidency::HostOwned,
        stride_alignment: args.stride_alignment,
        plane_alignment: args.plane_alignment,
    })?;
    Ok(MaskFrame::from_frame_unchecked(frame))
}

pub fn allocate_frame_like(args: AllocateFrameLike<'_>) -> EidosResult<FrameLease> {
    let src_format = args.src.meta().format;
    let format = MediaFormat::new(
        args.fourcc,
        src_format.resolution,
        args.color_space.unwrap_or(src_format.color),
    );
    FrameLease::allocate(eidos_core::FrameAllocation {
        format,
        timestamp: args.timestamp,
        mutability: FrameMutability::Mutable,
        residency: FrameResidency::HostOwned,
        stride_alignment: args.stride_alignment,
        plane_alignment: args.plane_alignment,
    })
    .map_err(Into::into)
}
