//! Frame creation.
//!
//! Every helper here allocates host-owned, mutable frames through Styx, so
//! stride, plane layout and the per-format default color space come from one
//! place. [`frame_in_region`] and [`mask_in_region`] build the same frames
//! over caller-provided memory instead (a Styx [`MemoryRegion`] made with
//! `from_static_mut` / `from_raw_mut`), so an op writes its output straight
//! into the caller's buffer, with or without `std`. Reading pixels back out
//! uses Styx directly:
//! [`FrameLease::to_visible_vec`] and [`FrameLease::copy_visible_to_slice`]
//! return tightly packed visible rows, plane after plane.

use crate::{
    ChromaSubsampling, ColorSpace, EidosError, EidosResult, FourCc, FrameLease, FrameMutability,
    FrameResidency, FrameStorageKind, MaskFrame, MediaFormat, MemoryRegion, PlaneLayout,
    RegionHooks,
};
use eidos_core::{ExternalBacking, FrameMeta, Resolution};
use smallvec::SmallVec;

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

/// The bytes a `width` x `height` frame of `fourcc` takes in caller memory:
/// the size [`frame_in_region`] needs its region to have at least. The
/// layout is [`allocate`]'s: rows packed tightly, planes one after another.
pub fn region_frame_bytes(fourcc: FourCc, width: u32, height: u32) -> EidosResult<usize> {
    Ok(layouts_end(&region_layouts(fourcc, width, height)?))
}

/// A `width` x `height` frame of `fourcc` (the format's default color space,
/// timestamp 0) over caller-provided memory, which an op writes in place:
/// pass it as the op's output and the pixels land in the caller's buffer.
/// The layout is [`allocate`]'s (rows packed tightly, planes one after
/// another from the region's start; [`region_frame_bytes`] is its size), so
/// an op that checks its output's shape keeps the frame rather than
/// allocating a new one.
///
/// The region must be writable (`MemoryRegion::from_static_mut` or
/// `from_raw_mut`) and at least [`region_frame_bytes`] long. Its bytes are
/// taken as they are (not zeroed). The frame writes them while it is the
/// region's one owner; once it is shared, `finish_cpu_write` is called or
/// it is dropped, the region's `RegionHooks::end_cpu_write` has run and the
/// caller (or a device) reads the result. The region is released when the
/// last frame over it drops.
pub fn frame_in_region<H: RegionHooks>(
    fourcc: FourCc,
    width: u32,
    height: u32,
    region: MemoryRegion<H>,
) -> EidosResult<FrameLease> {
    if !region.is_writable() {
        return Err(EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        });
    }
    let layouts = region_layouts(fourcc, width, height)?;
    // The region's length (the trait's query: no CPU-access hook runs).
    let available = ExternalBacking::backing_bytes(&region).unwrap_or(0);
    if available < layouts_end(&layouts) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "caller memory is smaller than the frame",
        });
    }
    let format = MediaFormat::with_default_color(fourcc, resolution(width, height)?);
    Ok(FrameLease::from_region(
        FrameMeta::new(format, 0),
        layouts,
        region,
    ))
}

/// A `width` x `height` binary mask over caller-provided memory
/// ([`frame_in_region`] for R8: `width * height` bytes).
pub fn mask_in_region<H: RegionHooks>(
    width: u32,
    height: u32,
    region: MemoryRegion<H>,
) -> EidosResult<MaskFrame> {
    Ok(MaskFrame::from_frame_unchecked(frame_in_region(
        FourCc::R8,
        width,
        height,
        region,
    )?))
}

fn layouts_end(layouts: &[PlaneLayout]) -> usize {
    layouts
        .last()
        .map_or(0, |layout| layout.offset.saturating_add(layout.len))
}

/// [`allocate`]'s plane layouts (Styx's default: no stride or plane
/// alignment), with the planes one after another in one buffer.
fn region_layouts(
    fourcc: FourCc,
    width: u32,
    height: u32,
) -> EidosResult<SmallVec<[PlaneLayout; 3]>> {
    resolution(width, height)?;
    let unknown = EidosError::UnsupportedFormat { fourcc };
    let (width, height) = (width as usize, height as usize);
    let (half_width, half_height) = (width.div_ceil(2), height.div_ceil(2));
    let info = fourcc.layout_info();
    // (row bytes, rows) per plane.
    let planes: SmallVec<[(usize, usize); 3]> = match info.storage {
        FrameStorageKind::Packed | FrameStorageKind::RawBayer => {
            let row_bytes = info.first_plane_visible_row_bytes(width).ok_or(unknown)?;
            SmallVec::from_slice(&[(row_bytes, height)])
        }
        FrameStorageKind::SemiPlanar => match info.planes.subsampling {
            Some(ChromaSubsampling::Cs420) => {
                SmallVec::from_slice(&[(width, height), (width, half_height)])
            }
            Some(ChromaSubsampling::Cs422) => {
                SmallVec::from_slice(&[(width, height), (width, height)])
            }
            Some(ChromaSubsampling::Cs444) => {
                SmallVec::from_slice(&[(width, height), (width * 2, height)])
            }
            None => return Err(unknown),
        },
        FrameStorageKind::Planar => match info.planes.subsampling {
            Some(ChromaSubsampling::Cs420) => SmallVec::from_slice(&[
                (width, height),
                (half_width, half_height),
                (half_width, half_height),
            ]),
            Some(ChromaSubsampling::Cs422) => {
                SmallVec::from_slice(&[(width, height), (half_width, height), (half_width, height)])
            }
            Some(ChromaSubsampling::Cs444) => {
                SmallVec::from_slice(&[(width, height), (width, height), (width, height)])
            }
            None => SmallVec::from_slice(&[(width, height)]),
        },
        FrameStorageKind::Compressed | FrameStorageKind::OpaqueGpu | FrameStorageKind::Unknown => {
            return Err(unknown);
        }
    };
    let overflow = || EidosError::InvalidFrameDescriptor {
        reason: "frame size overflows",
    };
    let mut offset = 0usize;
    let mut layouts = SmallVec::new();
    for (stride, rows) in planes {
        let len = stride.checked_mul(rows).ok_or_else(overflow)?;
        layouts.push(PlaneLayout {
            offset,
            len,
            stride,
        });
        offset = offset.checked_add(len).ok_or_else(overflow)?;
    }
    Ok(layouts)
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
