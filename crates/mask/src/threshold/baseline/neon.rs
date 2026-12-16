#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use crate::ThresholdPolarity;
use crate::types::{BinaryRun, CompactRunImage, RowRun};
#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    int16x8_t, uint8x16_t, uint16x4_t, uint16x8_t, uint32x4_t, vaddq_s16, vaddq_u16, vaddq_u32,
    vaddvq_u16, vandq_u8, vandq_u16, vbicq_u8, vcgeq_u16, vcgeq_u32, vcgtq_u8, vcgtq_u16,
    vcgtq_u32, vcombine_u8, vcombine_u16, vdupq_n_s16, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32,
    vextq_s16, vextq_u16, vget_high_u8, vget_high_u16, vget_lane_u64, vget_low_u8, vget_low_u16,
    vgetq_lane_s16, vgetq_lane_u16, vgetq_lane_u64, vld1_u8, vld1q_u8, vld1q_u16, vld1q_u32,
    vld2q_u8, vmlal_n_u16, vmlaq_n_u16, vmovl_u8, vmovl_u16, vmull_u16, vmulq_u16, vmulq_u32,
    vorrq_u8, vpaddq_u8, vqmovn_u16, vqmovn_u32, vreinterpret_u64_u8, vreinterpretq_s16_u16,
    vreinterpretq_u8_u16, vreinterpretq_u16_s16, vreinterpretq_u16_u8, vreinterpretq_u64_u8,
    vshlq_n_u16, vshrn_n_u16, vst1_u8, vst1q_u8, vst1q_u16, vst1q_u32, vsubl_high_u8, vsubl_u8,
    vsubq_s16, vsubq_u16, vsubq_u32, vuzp1q_u8,
};

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::{vaddw_u8, vsubw_u8};

include!("neon_impl/local_stats_rows.rs");
include!("neon_impl/gaussian_hysteresis.rs");
include!("neon_impl/adaptive_mean_bitmask.rs");
include!("neon_impl/radius5_radius7_compact.rs");
include!("neon_impl/compact_core.rs");
include!("neon_impl/foreground_helpers.rs");
include!("neon_impl/radius3_bitmask.rs");
include!("neon_impl/hysteresis_sums.rs");
