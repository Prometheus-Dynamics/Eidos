//! Reusable temporary storage for Eidos operations.
//!
//! Algorithm crates should request buffers here for row caches, integral rows,
//! label images, traversal queues, graph work lists, and pyramids instead of
//! creating private scratch structs for each method. This crate owns storage
//! reuse and diagnostics, not algorithm-specific interpretation of the buffers.

mod owners;
mod scratch;
mod types;

pub use types::*;

#[cfg(test)]
mod tests;
