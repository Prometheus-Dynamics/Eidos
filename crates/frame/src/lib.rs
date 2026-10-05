//! Frame validation, format policy, ROI, and pixel access helpers.
//!
//! This crate owns host-readable/writable frame contracts and shared access
//! paths over Styx `FrameLease` data. CV method crates should use these helpers
//! instead of duplicating pixel indexing, chroma handling, or output allocation
//! policy.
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
pub mod backend_tally;
pub mod catalog;
pub mod derived_luma;
mod output;
mod pixels;
#[doc(hidden)]
pub mod row_execution;
#[doc(hidden)]
pub mod row_kernels;
mod sources;
mod types;
mod validation;
pub mod vector;
pub mod window_stats;
pub mod worker_scratch;

pub use allocation::*;
pub use output::*;
pub use pixels::*;
pub use sources::*;
pub use types::*;
pub use validation::*;

#[cfg(test)]
mod tests;
