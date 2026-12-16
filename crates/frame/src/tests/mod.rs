use super::*;
use core::ptr::NonNull;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    BufferMemory, BufferSize, ColorRange, FrameEntry, FramePool, Layouts, MediaFormat, MemoryKind,
    Resolution, Rgb8, Rgba8, allocate_host_frame, layouts_from_slice, plane_layout_with_stride,
};
mod allocation;
mod backend_tally;
mod borrowed;
mod frame_formats;
mod luma_motion;
mod luma_sources;
mod neon_frame;
mod neon_more;
mod output_scalar;
mod packed_color_rows;
#[cfg(feature = "simd")]
mod portable_simd;
mod pyramid;
mod resident;
mod rgb565;
mod roi_chroma;
mod row_blend_border;
mod row_core;
mod row_execution;
mod row_misc;
mod styx_batch1;
mod sum_morph;
mod vector;
mod vector_bench;
mod yuv_formats;

struct GpuOnlyBacking(usize);

#[allow(unsafe_code)]
// SAFETY: `cpu_ptr` is always `None`; no CPU pointer is ever dereferenced.
unsafe impl BufferMemory for GpuOnlyBacking {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Gpu
    }

    fn len(&self) -> usize {
        self.0
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        None
    }
}

/// A dma-buf the CPU has mapped read-only, as Styx maps ISP output: its planes
/// read like heap memory.
struct MappedDmabufBacking(Box<[u8]>);

impl MappedDmabufBacking {
    fn new(bytes: Vec<u8>) -> Self {
        Self(bytes.into_boxed_slice())
    }
}

#[allow(unsafe_code)]
// SAFETY: `self.0` is a heap-allocated `Box<[u8]>` owned by this value, never
// resized or mutated, and `cpu_writable()` is `false`.
unsafe impl BufferMemory for MappedDmabufBacking {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Dmabuf
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        NonNull::new(self.0.as_ptr() as *mut u8)
    }
}

/// A dma-buf the CPU has not mapped: no plane bytes.
struct UnmappedDmabufBacking(usize);

#[allow(unsafe_code)]
// SAFETY: `cpu_ptr` is always `None`; no CPU pointer is ever dereferenced.
unsafe impl BufferMemory for UnmappedDmabufBacking {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Dmabuf
    }

    fn len(&self) -> usize {
        self.0
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        None
    }
}

/// Host memory that is read-only to the CPU.
struct ReadOnlyHostBacking(Box<[u8]>);

#[allow(unsafe_code)]
// SAFETY: `self.0` is a heap-allocated `Box<[u8]>` owned by this value, never
// resized or mutated, and `cpu_writable()` is `false`.
unsafe impl BufferMemory for ReadOnlyHostBacking {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        NonNull::new(self.0.as_ptr() as *mut u8)
    }
}

fn external_frame(
    format: MediaFormat,
    timestamp_ns: u64,
    planes: &[PlaneLayout],
    memory: Box<dyn BufferMemory>,
) -> FrameLease {
    let layouts = layouts_from_slice(planes).expect("layouts");
    let size = BufferSize::new(memory.len().max(1), 0);
    let pool: FramePool<()> = FramePool::new(size, vec![memory]).expect("pool");
    pool.acquire(FrameEntry::new(0, timestamp_ns, format, layouts))
        .expect("acquire")
}

fn fill_plane(frame: &mut FrameLease, plane_index: usize, value: u8) {
    let mut planes = frame.write().expect("writable frame");
    planes.plane(plane_index).expect("plane").data.fill(value);
}

fn frame(fourcc: FourCc, width: u32, height: u32, stride: usize) -> FrameLease {
    frame_with_mutability(fourcc, width, height, stride, FrameMutability::Mutable)
}

fn frame_with_mutability(
    fourcc: FourCc,
    width: u32,
    height: u32,
    stride: usize,
    mutability: FrameMutability,
) -> FrameLease {
    let resolution = Resolution::new(width, height).expect("resolution");
    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Srgb, ColorRange::Full);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
    let layouts = Layouts::new(&[layout]).expect("single plane layout");
    let size = BufferSize::new(layout.len.max(1), 0);
    let pool: FramePool<()> = match mutability {
        FrameMutability::Mutable => FramePool::host(1, size).expect("host pool"),
        FrameMutability::ReadOnly => FramePool::new(
            size,
            vec![Box::new(ReadOnlyHostBacking(
                vec![0u8; size.payload].into_boxed_slice(),
            )) as Box<dyn BufferMemory>],
        )
        .expect("readonly pool"),
    };
    pool.acquire(FrameEntry::new(0, 0, format, layouts))
        .expect("acquire")
}

fn host_nv12(width: u32, height: u32) -> FrameLease {
    let format = MediaFormat::new(
        FourCc::NV12,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    allocate_host_frame(format, 0, None, None).expect("nv12")
}

fn gradient_3x3_oracle(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
    len: usize,
) -> u8 {
    let left = x.saturating_sub(1);
    let right = (x + 1).min(len.saturating_sub(1));
    let tl = i16::from(row0[left]);
    let tc = i16::from(row0[x]);
    let tr = i16::from(row0[right]);
    let ml = i16::from(row1[left]);
    let mr = i16::from(row1[right]);
    let bl = i16::from(row2[left]);
    let bc = i16::from(row2[x]);
    let br = i16::from(row2[right]);
    let (gx, gy, divisor) = match mode {
        Gradient3x3MagnitudeMode::Sobel => (
            (tr + 2 * mr + br) - (tl + 2 * ml + bl),
            (bl + 2 * bc + br) - (tl + 2 * tc + tr),
            4u16,
        ),
        Gradient3x3MagnitudeMode::Prewitt => (
            (tr + mr + br) - (tl + ml + bl),
            (bl + bc + br) - (tl + tc + tr),
            3u16,
        ),
        Gradient3x3MagnitudeMode::Scharr => (
            (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
            (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
            16u16,
        ),
    };
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

fn threshold_state_oracle(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

fn bt601_oracle(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}
