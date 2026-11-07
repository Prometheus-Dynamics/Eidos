//! Shared contracts for Eidos crates.
//!
//! This crate owns cross-crate value types, frame aliases re-exported from
//! Styx, semantic raster wrappers, and common error/report metadata. It should
//! not own image-processing algorithms, detector orchestration, codec loading,
//! or facade policy.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`. It
//! also holds the pieces every Eidos crate shares across those builds:
//! [`math`] (Styx's float methods over `libm`), [`sync`] (locks, once-cells,
//! atomics, [`thread_local!`]), [`time`] (stage timings), [`stage_timing`] (the opt-in sub-step timers'
//! clocks, join key and scratch/copy counters), [`stage_probe`] (stage
//! boundaries a bench's probe can measure) and
//! [`x86_feature_detected!`] (SIMD selection), plus [`prelude`].
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

pub use styx_core::{
    buffer::{
        BufferPool, CompanionKind, CpuAccess, ExternalBacking, FrameAllocation, FrameLease,
        FrameLeaseDescriptor, FrameMeta, FrameMutability, FramePlaneDescriptor, FramePlaneShape,
        FrameResidency, FrameValidationError, MemoryRegion, Plane, PlaneLayout, PlaneMut,
        RegionHooks, VisibleRow, VisibleRowMut, VisibleRows, VisibleRowsMut, box_downscale_luma_in,
        plane_layout_from_dims, plane_layout_with_stride,
    },
    format::{
        BitDepth, Channel, ChromaSubsampling, ColorSpace, FourCc, FrameLayoutInfo,
        FrameStorageKind, MediaFormat, PackedChannelOrder, PackedPixelSchema, PlaneSchema,
        Resolution,
    },
    // One row of `box_downscale_luma_in`: lets a level arriving by rows be
    // downscaled row by row into the same pixels.
    simd::box2_row,
};

extern crate alloc;
// The catalog derives name `::eidos_core`, also when used in this crate.
extern crate self as eidos_core;

pub mod catalog;
pub mod dataflow;
mod features;
pub mod math;
mod metrics;
pub mod prelude;
pub mod stage_probe;
pub mod stage_timing;
pub mod sync;
pub mod time;
mod values;

/// Re-exports the shims' macros expand to.
#[doc(hidden)]
pub mod __private {
    #[cfg(all(feature = "std", any(target_arch = "x86", target_arch = "x86_64")))]
    pub use std::is_x86_feature_detected;
    #[cfg(feature = "std")]
    pub use std::thread_local as std_thread_local;
}

/// The catalog derives (`eidos_core::catalog::params`), also at the root so
/// `#[derive(eidos_core::OpParams)]` reads naturally.
pub use eidos_macros::{OpParams, ParamEnum};
pub use features::*;
pub use metrics::*;
pub use values::*;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod tests;
