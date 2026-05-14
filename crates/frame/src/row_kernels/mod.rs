//! Shared row-kernel ownership boundary for CV crates.
//!
//! This module is public so sibling crates can route hot row work through
//! `eidos-frame`, but it is hidden from the stable API docs until the backend
//! surface settles. Scalar kernels are the correctness oracle. Optional x86,
//! neon, and simd modules are backend slots only; they must not define a
//! different algorithm.

pub mod scalar;

#[cfg(feature = "simd")]
pub mod simd;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub mod neon;

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
pub mod x86;
