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

pub use eidos_core::{
    BitDepth, ChromaSubsampling, ColorSpace, EidosError, FourCc, FrameLayoutInfo, FrameLease,
    FrameLeaseDescriptor, FrameMutability, FrameResidency, FrameStorageKind, MaskFrame,
    MediaFormat, MemoryRegion, OperationContext, PackedChannelOrder, Plane, PlaneLayout, PlaneMut,
    RasterRole, RegionHooks,
};

pub type EidosResult<T> = Result<T, EidosError>;

mod allocation;
#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
#[doc(hidden)]
pub mod armv7;
pub mod backend_tally;
mod borrowed;
pub mod catalog;
pub mod derived_luma;
mod output;
mod pixels;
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
pub use sources::*;
pub use types::*;
pub use validation::*;

#[cfg(test)]
mod tests;
