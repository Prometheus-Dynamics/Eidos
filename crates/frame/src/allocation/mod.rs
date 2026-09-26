//! Frame creation.
//!
//! Every helper here allocates host-owned, mutable frames through Styx, so
//! stride, plane layout and the per-format default color space come from one
//! place. Reading pixels back out uses Styx directly:
//! [`FrameLease::to_visible_vec`] and [`FrameLease::copy_visible_to_slice`]
//! return tightly packed visible rows, plane after plane.

use crate::{
    ColorSpace, EidosError, EidosResult, FourCc, FrameLease, FrameMutability, FrameResidency,
    MaskFrame, MediaFormat,
};
use eidos_core::Resolution;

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

/// Allocates a zeroed `width` x `height` frame of `fourcc` with the format's
/// default color space and timestamp 0.
pub fn allocate(fourcc: FourCc, width: u32, height: u32) -> EidosResult<FrameLease> {
    let format = MediaFormat::with_default_color(fourcc, resolution(width, height)?);
    Ok(FrameLease::allocate_host_owned(format, 0)?)
}

/// Allocates a zeroed `width` x `height` binary mask.
pub fn allocate_mask(width: u32, height: u32) -> EidosResult<MaskFrame> {
    Ok(MaskFrame::from_frame_unchecked(allocate(
        FourCc::R8,
        width,
        height,
    )?))
}

/// Allocates a zeroed frame with the format, color space and timestamp of
/// `src` but a new size, for operations whose output size differs from their
/// input (rotation, crop, resize).
pub fn allocate_resized_like(src: &FrameLease, width: u32, height: u32) -> EidosResult<FrameLease> {
    let src_format = src.meta().format;
    let format = MediaFormat::new(
        src_format.code,
        resolution(width, height)?,
        src_format.color,
    );
    Ok(src.allocate_like(format)?)
}

pub fn allocate_mask_like(args: AllocateMaskLike<'_>) -> EidosResult<MaskFrame> {
    let src_format = args.src.meta().format;
    let format = MediaFormat::new(FourCc::R8, src_format.resolution, ColorSpace::Unknown);
    let frame = allocate_format(
        format,
        args.timestamp,
        args.stride_alignment,
        args.plane_alignment,
    )?;
    Ok(MaskFrame::from_frame_unchecked(frame))
}

pub fn allocate_frame_like(args: AllocateFrameLike<'_>) -> EidosResult<FrameLease> {
    let src_format = args.src.meta().format;
    let format = MediaFormat::new(
        args.fourcc,
        src_format.resolution,
        args.color_space.unwrap_or(src_format.color),
    );
    allocate_format(
        format,
        args.timestamp,
        args.stride_alignment,
        args.plane_alignment,
    )
}

/// Creates a frame of `fourcc` from `bytes`: tightly packed visible rows,
/// plane after plane, exactly the frame's visible size (for example
/// `width * height` for R8 or `width * height * 3` for RGB3). The inverse is
/// [`FrameLease::to_visible_vec`].
pub fn from_bytes(
    fourcc: FourCc,
    width: u32,
    height: u32,
    bytes: &[u8],
) -> EidosResult<FrameLease> {
    let format = MediaFormat::with_default_color(fourcc, resolution(width, height)?);
    Ok(FrameLease::from_visible_bytes(format, 0, bytes)?)
}

fn resolution(width: u32, height: u32) -> EidosResult<Resolution> {
    Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "frame width and height must be non-zero",
    })
}

fn allocate_format(
    format: MediaFormat,
    timestamp: u64,
    stride_alignment: Option<usize>,
    plane_alignment: Option<usize>,
) -> EidosResult<FrameLease> {
    Ok(FrameLease::allocate(eidos_core::FrameAllocation {
        format,
        timestamp,
        mutability: FrameMutability::Mutable,
        residency: FrameResidency::HostOwned,
        stride_alignment,
        plane_alignment,
    })?)
}
