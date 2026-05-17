//! Reusable temporary storage for Eidos operations.
//!
//! Algorithm crates should request buffers here for row caches, integral rows,
//! label images, traversal queues, graph work lists, and pyramids instead of
//! creating private scratch structs for each method. This crate owns storage
//! reuse and diagnostics, not algorithm-specific interpretation of the buffers.

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod owners;
mod scratch;
mod types;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub use types::*;

#[cfg(test)]
mod tests;
