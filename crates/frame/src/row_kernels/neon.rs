//! AArch64 NEON backend slot.
//!
//! NEON kernels belong here when they preserve scalar row-kernel output exactly.
//! The stable row-kernel facade still lives in `scalar`; on aarch64 with the
//! `neon` feature enabled those facade calls dispatch to `pixels::neon` where a
//! matching backend exists, then fall back to scalar for uncovered rows.

pub use super::scalar::*;
