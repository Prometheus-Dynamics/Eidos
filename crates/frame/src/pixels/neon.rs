#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use super::{
    BinaryMaskCombineMode, BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode,
    GrayscaleArithmeticMode, LumaDifferenceMode,
};
use crate::PackedChannels;
#[cfg(target_arch = "arm")]
use crate::armv7::neon as neon_arch;
#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
use eidos_core::Rgba8;
use neon_arch::{
    int16x8_t, uint8x16_t, uint8x16x4_t, uint16x8_t, vabdq_u8, vabsq_s16, vaddlvq_u8, vaddq_s16,
    vaddq_u16, vandq_u8, vbicq_u8, vbslq_u8, vcgeq_u8, vcgeq_u16, vcgtq_u8, vcleq_u8, vcombine_u8,
    vcombine_u16, vdup_n_u8, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32, veorq_u8, vget_high_u8,
    vget_high_u16, vget_low_u8, vget_low_u16, vld1_u8, vld1q_u8, vld3q_u8, vld4q_u8, vmaxq_u8,
    vmaxvq_u8, vminq_u8, vminvq_u8, vmlal_u8, vmovl_u8, vmovl_u16, vmull_u8, vmulq_n_s16,
    vmulq_n_u32, vorrq_u8, vpaddlq_u8, vqaddq_u8, vqmovn_u16, vqsubq_u8, vreinterpretq_s16_u16,
    vreinterpretq_u8_u32, vreinterpretq_u16_s16, vshrn_n_u16, vshrn_n_u32, vshrq_n_u16, vst1q_u8,
    vst1q_u16, vst1q_u32, vst4q_u8, vsubl_high_u8, vsubl_u8, vsubq_s16, vuzp1q_u8,
};

include!("neon_impl/luma_fill_threshold.rs");
include!("neon_impl/packed_luma_difference.rs");
include!("neon_impl/overlay_median.rs");
include!("neon_impl/morphology_downscale.rs");
