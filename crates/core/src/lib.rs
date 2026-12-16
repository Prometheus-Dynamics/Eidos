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

pub use styx_format::{
    BitDepth, CfaOrder, Channel, ChromaSubsampling, ColorRange, ColorSpace, FormatInfo, FourCc,
    LayoutError, MAX_PLANES, MediaFormat, PackedChannelOrder, PackedPixel, PlaneGeometry,
    PlaneSize, Planes, Resolution, Storage, plane_geometry, plane_sizes,
};
#[cfg(target_has_atomic = "ptr")]
pub use styx_frame::SharedMemory;
pub use styx_frame::{
    AcquireError, BufferMemory, BufferSize, COPY_INTO, CopyError, CpuAccess, CpuRead,
    CropCopyError, CropError, CropRect, FrameEntry, FrameLease, FramePool, FrameProgressRef,
    HostMemory, Layouts, MemoryKind, Plane, PlaneLayout, PlaneMut, PlanesMut, PoolError,
    ProgressState, ProgressWait, SetError, SliceTiming, StaticMemory, packed_layouts,
};
// One row of `box_downscale_luma_in`: lets a level arriving by rows be
// downscaled row by row into the same pixels (SIMD on host, safe 32-bit SWAR
// on 32-bit MCUs).
pub mod box2;
pub use box2::{box2_row, box2_row_swar32, box2_row_u32, box4_row, box4_row_swar32, box4_row_u32};

/// Whether a frame's backing bytes can be written by the CPU (sole lease over writable memory)
/// or are read-only (shared or read-only backing).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FrameMutability {
    Mutable,
    ReadOnly,
}

/// Alias for Styx `next`'s [`MemoryKind`] (`Host`, `Memfd`, `Dmabuf`, `Gpu`).
pub type FrameResidency = MemoryKind;

extern crate alloc;
// The catalog derives name `::eidos_core`, also when used in this crate.
extern crate self as eidos_core;

pub mod catalog;
pub mod dataflow;
pub mod executor;
mod features;
pub mod frame_compat;
mod frame_ref;
pub mod math;
mod metrics;
pub mod prelude;
mod simd_path;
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
#[cfg(feature = "std")]
pub use executor::ScopedThreadExecutor;
pub use executor::{
    BandExecutor, InlineExecutor, for_each_weighted_band, for_each_weighted_band_mut,
};
pub use features::*;
pub use frame_compat::*;
pub use frame_ref::FrameRef;
pub use metrics::*;
pub use simd_path::SimdPath;
pub use values::*;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod tests;
