//! Reusable temporary storage for Eidos operations.
//!
//! Algorithm crates should request buffers here for row caches, integral rows,
//! label images, traversal queues, graph work lists, and pyramids instead of
//! creating private scratch structs for each method. This crate owns storage
//! reuse and diagnostics, not algorithm-specific interpretation of the buffers.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

#[cfg(test)]
mod accel;
mod arena;
#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(any(
    all(feature = "neon", target_arch = "arm", target_os = "linux"),
    all(feature = "rvv", target_arch = "riscv64", target_os = "linux"),
))]
mod auxv;
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
mod owners;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
/// `alloc`'s names for the `no_std` build (this crate does not depend on
/// `eidos-core`, which has the shared prelude).
mod prelude {
    pub(crate) use alloc::borrow::ToOwned;
    pub(crate) use alloc::format;
    pub(crate) use alloc::string::String;
    pub(crate) use alloc::vec::Vec;
}
mod scratch;
mod types;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub use arena::ScratchBumpArena;
pub use types::*;

#[cfg(test)]
mod tests;
