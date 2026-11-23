use super::*;
use eidos_core::{
    BufferPool, FrameMeta, MediaFormat, Resolution, Rgb8, Rgba8, plane_layout_with_stride,
};
use smallvec::smallvec;
use std::sync::Arc;
use styx_core::buffer::{CpuAccess, ExternalBacking};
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
mod resident;
mod roi_chroma;
mod row_blend_border;
mod row_core;
mod row_execution;
mod row_misc;
mod sum_morph;
mod vector;
mod vector_bench;
mod yuv_formats;

struct GpuOnlyBacking;

impl ExternalBacking for GpuOnlyBacking {
    fn plane_data(&self, _index: usize) -> Option<&[u8]> {
        None
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::GpuTexture
    }
}

/// A dma-buf the CPU has mapped, as Styx maps ISP output: its planes read like
/// heap memory.
struct MappedDmabufBacking(Vec<u8>);

impl ExternalBacking for MappedDmabufBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.0.as_slice())
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::Dmabuf
    }

    fn cpu_access(&self) -> CpuAccess {
        CpuAccess::Cached
    }
}

/// A dma-buf mapped with `access` (Styx reports a soft-ISP dma-heap lease as
/// `Cached`, an ISP buffer mapped write-combined as `Uncached`).
struct DmabufWithAccess(Vec<u8>, CpuAccess);

impl ExternalBacking for DmabufWithAccess {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.0.as_slice())
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::Dmabuf
    }

    fn cpu_access(&self) -> CpuAccess {
        self.1
    }
}

/// A dma-buf the CPU has not mapped: no plane bytes.
struct UnmappedDmabufBacking;

impl ExternalBacking for UnmappedDmabufBacking {
    fn plane_data(&self, _index: usize) -> Option<&[u8]> {
        None
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::Dmabuf
    }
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
    let pool = BufferPool::with_limits(1, layout.len, 1);
    FrameLease::single_plane(
        FrameMeta::new(format, 0).with_mutability(mutability),
        pool.lease(),
        layout.len,
        stride,
    )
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
