//! Frame validation, format policy, ROI, and pixel access helpers.
//!
//! This crate owns host-readable/writable frame contracts and shared access
//! paths over Styx `FrameLease` data. CV method crates should use these helpers
//! instead of duplicating pixel indexing, chroma handling, or output allocation
//! policy.
//!
//! # Wrapping a foreign frame
//!
//! A host frame that the crate does not own (a Daedalus `FrameView` or
//! `SharedFrame` plane, a mapped DMA buffer) is read in place with
//! [`BorrowedLuma`]: `BorrowedLuma::new(fourcc, bytes, width, height, stride)`
//! checks a one-byte luma plane (GREY, R8, or the Y plane of NV12, NV21, I420
//! and YV12) and borrows its bytes, and the `unsafe`
//! [`BorrowedLuma::from_raw_parts`] does the same for a raw pointer. Rows
//! are `stride` bytes apart and their first `width` bytes are pixels; the
//! last row need not be padded. No copy, no allocation; see
//! `docs/portability.md`, "Frames in caller memory".
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`: SIMD
//! backends are chosen from the target's compile-time features (NEON is the
//! AArch64 baseline), `row_execution` runs serially (`rayon` implies `std`),
//! and the shared state uses `eidos_core::sync`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

#[cfg(target_has_atomic = "ptr")]
pub use eidos_core::SharedMemory;
pub use eidos_core::{
    BitDepth, BufferMemory, BufferSize, ChromaSubsampling, ColorRange, ColorSpace, CropCopyError,
    CropError, CropRect, EidosError, FOURCC_RGB565, FOURCC_RGB565_BE, FormatInfo, FourCc,
    FrameEntry, FrameLease, FrameLeaseCompat, FrameLeaseDescriptor, FrameMutability,
    FramePlaneShape, FramePool, FrameProgressRef, FrameRef, FrameResidency, HostMemory, Layouts,
    MaskFrame, MediaFormat, MemoryKind, OperationContext, PackedChannelOrder, Plane, PlaneLayout,
    PlaneMut, PlaneMutView, PlaneView, ProgressState, ProgressWait, RasterRole, Resolution,
    SliceTiming, StaticMemory, Storage,
};

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod allocation;
pub mod arm_core;
#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
#[doc(hidden)]
pub mod armv7;
#[cfg(any(
    all(feature = "rvv", target_arch = "riscv64"),
    all(feature = "neon", target_arch = "arm", target_os = "linux"),
    all(feature = "std", target_arch = "aarch64"),
))]
mod auxv;
pub mod backend_tally;
mod borrowed;
pub mod catalog;
pub mod derived_luma;
mod output;
mod pixels;
pub mod pyramid;
mod resident;
pub mod rgb565;
#[doc(hidden)]
pub mod row_execution;
#[doc(hidden)]
pub mod row_kernels;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[doc(hidden)]
pub mod rvv;
mod sources;
mod types;
mod validation;
pub mod vector;
pub mod window_stats;
pub mod worker_scratch;

pub use allocation::*;
pub use borrowed::*;
pub use output::*;
pub use pixels::*;
pub use pyramid::*;
pub use resident::*;
pub use sources::*;
pub use types::*;
pub use validation::*;

/// Whether the `neon` kernels may run on this core: always on aarch64, where
/// NEON is in the base ISA, and on 32-bit ARM when [`armv7::available`] found
/// it. Every armv7 `neon` entry checks it first and declines (scalar code
/// runs) without NEON.
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[doc(hidden)]
#[inline(always)]
pub fn neon_ready() -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
    #[cfg(target_arch = "arm")]
    {
        armv7::available()
    }
}

/// The backend the `neon` kernels report: `CvBackendKind::NeonArmv7` on
/// 32-bit ARM, `CvBackendKind::Neon` elsewhere (aarch64).
#[doc(hidden)]
pub const NEON_BACKEND: eidos_core::CvBackendKind = if cfg!(target_arch = "arm") {
    eidos_core::CvBackendKind::NeonArmv7
} else {
    eidos_core::CvBackendKind::Neon
};

#[cfg(test)]
mod tests;

/// The kernels this crate was built with ([`eidos_core::SimdPath`]).
pub const SIMD_PATH: eidos_core::SimdPath = eidos_core::simd_path!();
