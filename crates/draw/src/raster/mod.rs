#![allow(clippy::too_many_arguments)]

mod basic;
pub(crate) use basic::*;
mod polygon;
pub(crate) use polygon::*;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub(crate) mod rvv;
mod stroke;
pub(crate) use stroke::*;
// Tag-id labels are its only callers so far (the `aruco` feature).
#[cfg(feature = "aruco")]
mod text;
#[cfg(feature = "aruco")]
pub(crate) use text::*;
