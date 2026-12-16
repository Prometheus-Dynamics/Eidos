use crate::{
    EidosResult, PackedChannels, PackedColorChannel, PackedOverlayBlendMode, packed_row_prefix,
    packed_row_prefix_mut, row_prefix, row_prefix_mut,
};
use core::mem::size_of;
use eidos_core::sync::OnceLock;
use eidos_core::{EidosError, PixelValue, Rgb8, Rgba8, VisibleRows};

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon_draw;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon_sad;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub use neon_draw::paint_run;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub use rvv::paint_run;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

include!("fallback/byte_word.rs");
include!("fallback/packed_pixel_io.rs");
include!("fallback/luma_threshold.rs");
include!("fallback/grayscale_difference.rs");
include!("fallback/color_conversion_downscale.rs");
include!("fallback/packed_luma_alpha.rs");
include!("fallback/scalar_row_ops.rs");
include!("fallback/mask_morphology.rs");
