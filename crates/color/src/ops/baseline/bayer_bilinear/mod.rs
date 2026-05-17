pub(crate) use super::*;

mod component_math;
mod dispatch;
mod fallback_pixels;
mod fast_paths;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod plan;
mod row_writers;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub(crate) use component_math::*;
pub(crate) use dispatch::demosaic_bayer_to_packed;
pub(crate) use fallback_pixels::*;
pub(crate) use fast_paths::*;
pub(crate) use plan::*;
pub(crate) use row_writers::*;
