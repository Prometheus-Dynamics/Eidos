//! Frame filters and enhancement operations for Eidos.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;
pub use eidos_core::{EdgeFrame, LumaFrame};
pub use eidos_sampling::BorderMode;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod adjustments;
mod backend;
mod blur;
mod border_pad;
pub mod catalog;
mod clahe;
mod contracts;
mod convolution;
mod edges;
mod lanes;
mod pyramid;
mod scratch_pool;
mod types;
mod validation;

pub use pyramid::{downsample_luma_2x_area, downsample_luma_2x_nearest};
pub use types::*;

#[cfg(test)]
mod tests;
