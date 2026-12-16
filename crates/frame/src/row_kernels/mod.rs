//! Shared row-kernel ownership boundary for CV crates.
//!
//! This module is public so sibling crates can route hot row work through
//! `eidos-frame`, but it is hidden from the stable API docs until the backend
//! surface settles. Scalar kernels are the correctness oracle. Optional x86,
//! neon, and simd modules are backend slots only; they must not define a
//! different algorithm.

pub mod median;
pub mod scalar;

pub use median::{
    median_5x5_u8_clamp_row, median_5x5_u8_clamp_row_pair_sorted_columns,
    median_5x5_u8_clamp_row_sorted_columns, median_7x7_u8_clamp_row,
};

#[cfg(any(feature = "simd", feature = "x86", feature = "neon", feature = "rvv"))]
mod speckle;
#[cfg(any(feature = "simd", feature = "x86", feature = "neon", feature = "rvv"))]
pub use speckle::{
    Speckle3x3RowPairBackend, Speckle3x3RowPairInteriorKernel, Speckle3x3RowPairInteriorPlan,
};

#[cfg(any(feature = "simd", feature = "x86", feature = "neon", feature = "rvv"))]
mod median5_backend;
#[cfg(any(feature = "simd", feature = "x86", feature = "neon", feature = "rvv"))]
pub use median5_backend::{
    Median5x5RowPairBackend, Median5x5RowPairKernel, Median5x5RowPairPlan,
    median_5x5_row_pair_scratch_bytes,
};

#[cfg(feature = "simd")]
pub mod simd;

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
pub mod neon;

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub mod rvv;

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
pub mod x86;
