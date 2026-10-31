pub(crate) use super::*;
use eidos_frame::{fill_packed4_pattern_row, fill_u8_row};

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;
pub(crate) const AFFINE_FIXED_SHIFT: i32 = 16;
pub(crate) const AFFINE_FIXED_SCALE: f32 = (1u32 << AFFINE_FIXED_SHIFT) as f32;

mod axis_aligned;
mod fixed_affine;
mod fixed_math;
mod fixed_perspective;

pub(crate) use axis_aligned::*;
pub(crate) use fixed_affine::*;
pub(crate) use fixed_math::*;
pub(crate) use fixed_perspective::*;
