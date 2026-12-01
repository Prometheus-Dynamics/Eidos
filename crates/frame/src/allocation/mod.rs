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
    FrameLease, FrameMutability, FramePool, FrameRef, Layouts, MaskFrame, MediaFormat, PlaneLayout,
    Resolution,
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
    let layouts = eidos_core::eidos_packed_layouts(fourcc, width, height, None, None)?;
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
    let layouts = eidos_core::eidos_packed_layouts(fourcc, width, height, None, None)?;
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

/// Wraps a caller-provided buffer (read-only or writable, e.g. a hardware
/// ISP / V4L2 / video-decoder DMA buffer) as a zero-copy planar or semi-planar
/// YUV 4:2:0 [`FrameLease`] (`NV12`, `NV21`, `I420`, `YU12`, `YV12`) with row
/// stride `y_stride >= width`.
///
/// The Y plane starts at offset `0` with `y_stride * height` bytes, followed
/// immediately by the UV plane (`NV12`/`NV21`, stride `y_stride`) or the U and
/// V planes (`I420`/`YU12`/`YV12`, stride `y_stride.div_ceil(2)`). For buffers
/// with custom vertical padding or chroma strides, use
/// [`yuv420_planes_in_memory`].
pub fn yuv420_in_memory<M: BufferMemory + 'static>(
    fourcc: FourCc,
    width: u32,
    height: u32,
    y_stride: usize,
    memory: M,
) -> EidosResult<FrameLease> {
    if !matches!(
        fourcc,
        FourCc::NV12 | FourCc::NV21 | FourCc::I420 | FourCc::YU12 | FourCc::YV12
    ) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    let w = width as usize;
    let h = height as usize;
    if width == 0 || height == 0 || !width.is_multiple_of(2) || !height.is_multiple_of(2) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "YUV420 frame width and height must be non-zero and even",
        });
    }
    if y_stride < w {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "YUV420 Y plane stride is smaller than width",
        });
    }
    let y_len = y_stride
        .checked_mul(h)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUV420 Y plane size overflows",
        })?;
    let chroma_h = h / 2;
    if matches!(fourcc, FourCc::NV12 | FourCc::NV21) {
        let uv_len = y_stride
            .checked_mul(chroma_h)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "YUV420 UV plane size overflows",
            })?;
        yuv420_planes_in_memory(
            fourcc,
            width,
            height,
            &[
                PlaneLayout::new(0, y_stride, y_len),
                PlaneLayout::new(y_len, y_stride, uv_len),
            ],
            memory,
        )
    } else {
        let uv_stride = y_stride.div_ceil(2);
        let uv_len = uv_stride
            .checked_mul(chroma_h)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "YUV420 chroma plane size overflows",
            })?;
        let v_offset = y_len
            .checked_add(uv_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "YUV420 chroma plane offset overflows",
            })?;
        yuv420_planes_in_memory(
            fourcc,
            width,
            height,
            &[
                PlaneLayout::new(0, y_stride, y_len),
                PlaneLayout::new(y_len, uv_stride, uv_len),
                PlaneLayout::new(v_offset, uv_stride, uv_len),
            ],
            memory,
        )
    }
}

/// Wraps a caller-provided buffer (read-only or writable) with explicit
/// per-plane offsets and strides as a zero-copy planar or semi-planar YUV 4:2:0
/// [`FrameLease`] (`NV12`, `NV21`, `I420`, `YU12`, `YV12`).
///
/// Ideal for hardware ISP / video-codec buffers with macroblock-aligned
/// vertical padding between the Y and chroma planes.
pub fn yuv420_planes_in_memory<M: BufferMemory + 'static>(
    fourcc: FourCc,
    width: u32,
    height: u32,
    planes: &[PlaneLayout],
    memory: M,
) -> EidosResult<FrameLease> {
    if !matches!(
        fourcc,
        FourCc::NV12 | FourCc::NV21 | FourCc::I420 | FourCc::YU12 | FourCc::YV12
    ) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    let res = resolution(width, height)?;
    let layouts = Layouts::new(planes).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "invalid plane count for YUV420 frame",
    })?;
    let needed = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "YUV420 frame layout span overflows",
    })?;
    if memory.len() < needed {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "caller memory is smaller than YUV420 plane layouts",
        });
    }
    let format = MediaFormat::with_defaults(fourcc, res);
    let buf_len = memory.len().max(1);
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(buf_len, 0),
        vec![Box::new(memory) as Box<dyn BufferMemory>],
    )?;
    let frame = pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
    crate::validate_frame_layout(&frame)?;
    Ok(frame)
}

/// Wraps the contiguous Y plane of a hardware ISP / V4L2 / video-decoder
/// YUV 4:2:0 buffer directly as a zero-copy strided `GREY` [`FrameLease`]
/// (read-only or writable) without touching or describing chroma planes.
pub fn yuv420_y_plane_as_luma_in_memory<M: BufferMemory + 'static>(
    width: u32,
    height: u32,
    y_stride: usize,
    y_offset: usize,
    memory: M,
) -> EidosResult<FrameLease> {
    let res = resolution(width, height)?;
    let w = width as usize;
    let h = height as usize;
    if y_stride < w {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma plane stride is smaller than width",
        });
    }
    let min_len = (h - 1)
        .checked_mul(y_stride)
        .and_then(|s| s.checked_add(w))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane byte length overflows",
        })?;
    let end = y_offset
        .checked_add(min_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane end overflows",
        })?;
    if memory.len() < end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "caller memory is smaller than Y plane bounds",
        });
    }
    let y_len = y_stride
        .checked_mul(h)
        .filter(|&full| {
            y_offset
                .checked_add(full)
                .is_some_and(|e| e <= memory.len())
        })
        .unwrap_or(min_len);
    let layouts = Layouts::new(&[PlaneLayout::new(y_offset, y_stride, y_len)]).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "failed to construct luma plane layout",
        },
    )?;
    let format = MediaFormat::with_defaults(FourCc::GREY, res);
    let buf_len = memory.len().max(1);
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(buf_len, 0),
        vec![Box::new(memory) as Box<dyn BufferMemory>],
    )?;
    Ok(pool.acquire(FrameEntry::new(0, 0, format, layouts))?)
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
