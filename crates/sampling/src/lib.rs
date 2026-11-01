//! Sampling policies and frame sample access primitives.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::{EidosError, EidosResult, FourCc, PixelValue, Rgb8, Rgba8};
use eidos_frame::{
    FrameFormatClass, FrameRoi, LumaRows, PackedColorRows, read_pixel_value, read_rgb8, read_rgba8,
};

#[cfg(test)]
mod accel;
pub mod catalog;
mod types;
pub use types::*;
mod coefficients;
mod dense_remap;
mod format_policy;
mod luma_sampling;
pub use luma_sampling::*;
mod quad;
pub use quad::*;
mod luma_interpolation;
pub use luma_interpolation::*;
mod grid;
pub use grid::*;
mod color_sampling;
pub use color_sampling::*;
mod border;
pub use border::*;
mod math;
mod ops;
pub(crate) use math::*;
pub use ops::{LumaGridSampler, LumaPatchExtractor, LumaRemapper};

#[cfg(test)]
mod tests;
