//! Frame creation.
//!
//! Every helper here allocates host-owned, mutable frames through Styx, so
//! stride, plane layout and the per-format default color space come from one
//! place. [`frame_in_memory`] and [`mask_in_memory`] build the same frames
//! over caller-provided memory instead (a Styx [`BufferMemory`]), so an op
//! writes its output straight into the caller's buffer, with or without `std`.
//! Reading pixels back out uses [`FrameLeaseCompat::to_visible_vec`].

use crate::{
    BufferMemory, BufferSize, ColorRange, ColorSpace, EidosError, EidosResult, FourCc, FrameEntry,
    FrameLease, FrameMutability, FramePool, FrameRef, MaskFrame, MediaFormat, Resolution,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy)]
pub struct AllocateMaskLike<'a> {
    pub src: FrameRef<'a>,
    pub timestamp: u64,
    pub stride_alignment: Option<usize>,
    pub plane_alignment: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct AllocateFrameLike<'a> {
    pub src: FrameRef<'a>,
    pub fourcc: FourCc,
    pub color_space: Option<ColorSpace>,
    pub timestamp: u64,
    pub stride_alignment: Option<usize>,
    pub plane_alignment: Option<usize>,
}

/// Allocates a zeroed `width` x `height` frame of `fourcc` with the format's
/// default color space and timestamp 0.
pub fn allocate(fourcc: FourCc, width: u32, height: u32) -> EidosResult<FrameLease> {
    let format = MediaFormat::with_defaults(fourcc, resolution(width, height)?);
    eidos_core::allocate_host_frame(format, 0, None, None)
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
pub fn allocate_resized_like<'a>(
    src: impl Into<FrameRef<'a>>,
    width: u32,
    height: u32,
) -> EidosResult<FrameLease> {
    let src = src.into();
    let src_format = *src.format();
    let format = MediaFormat::new(
        src_format.code,
        resolution(width, height)?,
        src_format.color,
        src_format.range,
    );
    eidos_core::allocate_host_frame(format, src.timestamp_ns(), None, None)
}

pub fn allocate_mask_like(args: AllocateMaskLike<'_>) -> EidosResult<MaskFrame> {
    let src_format = *args.src.format();
    let format = MediaFormat::new(
        FourCc::R8,
        src_format.resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let frame = eidos_core::allocate_host_frame(
        format,
        args.timestamp,
        args.stride_alignment,
        args.plane_alignment,
    )?;
    Ok(MaskFrame::from_frame_unchecked(frame))
}

pub fn allocate_frame_like(args: AllocateFrameLike<'_>) -> EidosResult<FrameLease> {
    let src_format = *args.src.format();
    let format = MediaFormat::new(
        args.fourcc,
        src_format.resolution,
        args.color_space.unwrap_or(src_format.color),
        src_format.range,
    );
    eidos_core::allocate_host_frame(
        format,
        args.timestamp,
        args.stride_alignment,
        args.plane_alignment,
    )
}

/// Creates a frame of `fourcc` from `bytes`: tightly packed visible rows,
/// plane after plane, exactly the frame's visible size (for example
/// `width * height` for R8 or `width * height * 3` for RGB3). The inverse is
/// [`eidos_core::FrameLeaseCompat::to_visible_vec`].
pub fn from_bytes(
    fourcc: FourCc,
    width: u32,
    height: u32,
    bytes: &[u8],
) -> EidosResult<FrameLease> {
    let format = MediaFormat::with_defaults(fourcc, resolution(width, height)?);
    eidos_core::frame_from_visible_bytes(format, 0, bytes)
}

/// The bytes a `width` x `height` frame of `fourcc` takes in caller memory:
/// the size [`frame_in_memory`] needs its buffer to have at least. The
/// layout is [`allocate`]'s: rows packed tightly, planes one after another.
pub fn region_frame_bytes(fourcc: FourCc, width: u32, height: u32) -> EidosResult<usize> {
    resolution(width, height)?;
    let layouts = eidos_core::packed_layouts(fourcc, width, height, None, None)?;
    layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "frame size overflows",
    })
}

/// A `width` x `height` frame of `fourcc` (the format's default color space,
/// timestamp 0) over caller-provided memory, which an op writes in place:
/// pass it as the op's output and the pixels land in the caller's buffer.
///
/// The memory must be writable (`BufferMemory::cpu_writable() == true`) and at
/// least [`region_frame_bytes`] long. Its bytes are taken as they are (not
/// zeroed).
pub fn frame_in_memory<M: BufferMemory + 'static>(
    fourcc: FourCc,
    width: u32,
    height: u32,
    memory: M,
) -> EidosResult<FrameLease> {
    if !memory.cpu_writable() {
        return Err(EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        });
    }
    let res = resolution(width, height)?;
    let layouts = eidos_core::packed_layouts(fourcc, width, height, None, None)?;
    let needed = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "frame size overflows",
    })?;
    if memory.len() < needed {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "caller memory is smaller than the frame",
        });
    }
    let format = MediaFormat::with_defaults(fourcc, res);
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(needed.max(1), 0),
        vec![Box::new(memory) as Box<dyn BufferMemory>],
    )?;
    Ok(pool.acquire(FrameEntry::new(0, 0, format, layouts))?)
}

/// A `width` x `height` binary mask over caller-provided memory
/// ([`frame_in_memory`] for R8: `width * height` bytes).
pub fn mask_in_memory<M: BufferMemory + 'static>(
    width: u32,
    height: u32,
    memory: M,
) -> EidosResult<MaskFrame> {
    Ok(MaskFrame::from_frame_unchecked(frame_in_memory(
        FourCc::R8,
        width,
        height,
        memory,
    )?))
}

/// Read-only [`BufferMemory`] over `'static` bytes (e.g. a frame in flash; see B4/G5).
pub struct StaticMemory(&'static [u8]);

impl StaticMemory {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self(bytes)
    }
}

// SAFETY: `self.0` is `'static`, stays valid and immutable at its address for the lifetime of
// the program, and `cpu_writable()` is `false`.
#[allow(unsafe_code)]
unsafe impl BufferMemory for StaticMemory {
    fn kind(&self) -> eidos_core::MemoryKind {
        eidos_core::MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
        core::ptr::NonNull::new(self.0.as_ptr().cast_mut())
    }
}

/// Writable [`BufferMemory`] over an exclusively owned `'static mut [u8]` buffer (see B4/G5).
pub struct StaticMutMemory(&'static mut [u8]);

impl StaticMutMemory {
    pub fn new(bytes: &'static mut [u8]) -> Self {
        Self(bytes)
    }
}

// SAFETY: `self.0` is exclusively owned by `StaticMutMemory`, stays valid at its address for
// the lifetime of the value, and `FramePool` enforces sole-owner exclusive access for writes.
#[allow(unsafe_code)]
unsafe impl BufferMemory for StaticMutMemory {
    fn kind(&self) -> eidos_core::MemoryKind {
        eidos_core::MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
        core::ptr::NonNull::new(self.0.as_ptr().cast_mut())
    }

    fn cpu_writable(&self) -> bool {
        true
    }
}

fn resolution(width: u32, height: u32) -> EidosResult<Resolution> {
    Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "frame width and height must be non-zero",
    })
}
