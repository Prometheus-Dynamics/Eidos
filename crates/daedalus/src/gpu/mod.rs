//! The `gpu` backend (wgpu: Vulkan, Metal, DX12): the GPU paths of the nodes
//! that have one, behind the `gpu` feature. See [`crate::backend`] for how a
//! node chooses it.
//!
//! The kernels are WGSL kept portable to the small GPUs Eidos runs on
//! (Broadcom V3D through Mesa v3dv, Arm Mali): buffers of packed `u32`
//! words, no subgroups, at most 16 KiB of workgroup memory and 256
//! invocations per workgroup, no 64-bit integers, no atomics, no `f16`.
//!
//! Persistent GPU state (pipelines, buffers, a TSDF volume) lives in the
//! node's state. A node submits on one tick and takes the result on a later
//! one ([`Readback`]): the vision core never waits on the GPU inside a tick,
//! except in the whole-keyframe mode that has no budget.

mod device;
pub(crate) mod invert;
mod readback;
mod sweep;
mod tsdf;

pub use device::GpuDevice;
pub use invert::GpuInvert;
pub use readback::{ReadState, Readback};
pub use sweep::{GpuSweep, MAX_GPU_PLANES, MAX_GPU_VIEWS, SgmKernel, SweepForm, SweepPoll};
pub use tsdf::{BLOCK_BYTES, GpuTsdf, PAGE_BLOCKS};

/// Workgroup counts for `groups` workgroups in one dimension, split into two
/// when they exceed the 65535 a dimension allows.
pub(crate) fn workgroups(groups: u32) -> (u32, u32) {
    if groups <= 65535 {
        (groups.max(1), 1)
    } else {
        (65535, groups.div_ceil(65535))
    }
}
