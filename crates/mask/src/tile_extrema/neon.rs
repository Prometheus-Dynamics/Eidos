#![allow(unsafe_code)]
#![cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]

//! AArch64 and ARMv7 NEON kernels for [`super::TileExtremaThreshold`].
//!
//! On `aarch64` these call `core::arch::aarch64` directly (NEON is baseline).
//! On 32-bit `arm` (`armv7-unknown-linux-musleabihf`, Cortex-A7 class) they use
//! `eidos_frame::armv7::neon`'s matching inline-asm shims, gated at runtime by
//! `eidos_frame::armv7::available()`.

use super::TileCutoffMode;
use crate::types::{ReservedRowRuns, RowRun, append_bit_runs_reserved_u64};

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::*;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon::*;

/// Returns whether NEON is usable at runtime on this target.
#[inline(always)]
pub(super) fn available() -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
    #[cfg(target_arch = "arm")]
    {
        eidos_frame::armv7::available()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn h3_filter_neon(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
) -> usize {
    let mut x = 1usize;
    let end = tw - 1;
    let rmin = raw_min.as_ptr();
    let rmax = raw_max.as_ptr();
    let rmean = raw_mean.as_ptr();
    let dmin = h_min.as_mut_ptr();
    let dmax = h_max.as_mut_ptr();
    let dmean = h_mean.as_mut_ptr();
    while x + 16 <= end {
        unsafe {
            let mn_l = vld1q_u8(rmin.add(x - 1));
            let mn_c = vld1q_u8(rmin.add(x));
            let mn_r = vld1q_u8(rmin.add(x + 1));
            vst1q_u8(dmin.add(x), vminq_u8(vminq_u8(mn_l, mn_c), mn_r));

            let mx_l = vld1q_u8(rmax.add(x - 1));
            let mx_c = vld1q_u8(rmax.add(x));
            let mx_r = vld1q_u8(rmax.add(x + 1));
            vst1q_u8(dmax.add(x), vmaxq_u8(vmaxq_u8(mx_l, mx_c), mx_r));

            if need_mean {
                let m_l = vld1q_u8(rmean.add(x - 1));
                let m_c = vld1q_u8(rmean.add(x));
                let m_r = vld1q_u8(rmean.add(x + 1));
                vst1q_u8(dmean.add(x), vrhaddq_u8(vrhaddq_u8(m_l, m_r), m_c));
            }
        }
        x += 16;
    }
    if x < end && end >= 17 {
        let at = end - 16;
        unsafe {
            let mn_l = vld1q_u8(rmin.add(at - 1));
            let mn_c = vld1q_u8(rmin.add(at));
            let mn_r = vld1q_u8(rmin.add(at + 1));
            vst1q_u8(dmin.add(at), vminq_u8(vminq_u8(mn_l, mn_c), mn_r));

            let mx_l = vld1q_u8(rmax.add(at - 1));
            let mx_c = vld1q_u8(rmax.add(at));
            let mx_r = vld1q_u8(rmax.add(at + 1));
            vst1q_u8(dmax.add(at), vmaxq_u8(vmaxq_u8(mx_l, mx_c), mx_r));

            if need_mean {
                let m_l = vld1q_u8(rmean.add(at - 1));
                let m_c = vld1q_u8(rmean.add(at));
                let m_r = vld1q_u8(rmean.add(at + 1));
                vst1q_u8(dmean.add(at), vrhaddq_u8(vrhaddq_u8(m_l, m_r), m_c));
            }
        }
        return end;
    }
    x
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn v3_cutoffs_neon(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> (usize, bool) {
    let min_c = unsafe { vdupq_n_u8(min_contrast.max(1)) };
    let ones = unsafe { vdupq_n_u8(1) };
    let zero = unsafe { vdupq_n_u8(0) };
    let mut any_vec = zero;
    let mut x = 0usize;
    match mode {
        TileCutoffMode::GaussianMean { offset } => {
            let off_v = unsafe { vdupq_n_u8(offset) };
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    if vmaxvq_u8(active) == 0 {
                        vst1q_u8(cut.as_mut_ptr().add(x), zero);
                        x += 16;
                        continue;
                    }
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let ge_off = vcgeq_u8(bg, off_v);
                    let c = vqaddq_u8(vqsubq_u8(bg, off_v), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::AdaptiveMean {
            offset,
            range_shift,
        } => {
            let off_v = unsafe { vdupq_n_u8(offset) };
            let rs = range_shift.min(5);
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    if vmaxvq_u8(active) == 0 {
                        vst1q_u8(cut.as_mut_ptr().add(x), zero);
                        x += 16;
                        continue;
                    }
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let r_scaled = match rs {
                        0 => bg,
                        1 => vshrq_n_u8::<1>(bg),
                        2 => vshrq_n_u8::<2>(bg),
                        3 => vshrq_n_u8::<3>(bg),
                        4 => vshrq_n_u8::<4>(bg),
                        _ => vshrq_n_u8::<5>(bg),
                    };
                    let eff_off = vminq_u8(off_v, r_scaled);
                    let ge_off = vcgeq_u8(bg, eff_off);
                    let c = vqaddq_u8(vqsubq_u8(bg, eff_off), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::HybridMeanMid {
            offset,
            range_shift,
        } => {
            let off_v = unsafe { vdupq_n_u8(offset) };
            let rs = range_shift.min(5);
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    if vmaxvq_u8(active) == 0 {
                        vst1q_u8(cut.as_mut_ptr().add(x), zero);
                        x += 16;
                        continue;
                    }
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let mid = vrhaddq_u8(nmin, nmax);
                    let base = vrhaddq_u8(mid, bg);
                    let r_scaled = match rs {
                        0 => range,
                        1 => vshrq_n_u8::<1>(range),
                        2 => vshrq_n_u8::<2>(range),
                        3 => vshrq_n_u8::<3>(range),
                        4 => vshrq_n_u8::<4>(range),
                        _ => vshrq_n_u8::<5>(range),
                    };
                    let eff_off = vminq_u8(off_v, r_scaled);
                    let ge_off = vcgeq_u8(base, eff_off);
                    let c = vqaddq_u8(vqsubq_u8(base, eff_off), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::Extrema { frac_16, bias } => {
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    if vmaxvq_u8(active) == 0 {
                        vst1q_u8(cut.as_mut_ptr().add(x), zero);
                        x += 16;
                        continue;
                    }
                    let p8 = vrhaddq_u8(nmin, nmax);
                    let mut c = if frac_16 >= 8 {
                        p8
                    } else {
                        let p4 = vrhaddq_u8(nmin, p8);
                        if frac_16 <= 4 {
                            p4
                        } else {
                            let p6 = vrhaddq_u8(p4, p8);
                            match frac_16 {
                                5 => vrhaddq_u8(p4, p6),
                                6 => p6,
                                _ => vrhaddq_u8(p6, p8),
                            }
                        }
                    };
                    if bias > 0 {
                        c = vqaddq_u8(c, vdupq_n_u8(bias as u8));
                    } else if bias < 0 {
                        c = vmaxq_u8(vqsubq_u8(c, vdupq_n_u8(bias.unsigned_abs())), ones);
                    } else {
                        c = vmaxq_u8(c, ones);
                    }
                    let out = vandq_u8(c, active);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
    }
    let any_active = unsafe { vmaxvq_u8(any_vec) != 0 };
    (x, any_active)
}

#[inline(always)]
unsafe fn reduce_tile_minmax_neon<const TILE: usize>(
    vmin: uint8x16_t,
    vmax: uint8x16_t,
    dst_min: *mut u8,
    dst_max: *mut u8,
) {
    if TILE == 2 {
        unsafe {
            let mn1 = vpminq_u8(vmin, vmin);
            let mx1 = vpmaxq_u8(vmax, vmax);
            vst1_u8(dst_min, vget_low_u8(mn1));
            vst1_u8(dst_max, vget_low_u8(mx1));
        }
    } else if TILE == 4 {
        unsafe {
            let mn1 = vpminq_u8(vmin, vmin);
            let mn2 = vpminq_u8(mn1, mn1);
            let mx1 = vpmaxq_u8(vmax, vmax);
            let mx2 = vpmaxq_u8(mx1, mx1);
            core::ptr::write_unaligned(
                dst_min.cast::<u32>(),
                vgetq_lane_u32::<0>(vreinterpretq_u32_u8(mn2)),
            );
            core::ptr::write_unaligned(
                dst_max.cast::<u32>(),
                vgetq_lane_u32::<0>(vreinterpretq_u32_u8(mx2)),
            );
        }
    } else {
        unsafe {
            let mn1 = vpminq_u8(vmin, vmin);
            let mn2 = vpminq_u8(mn1, mn1);
            let mn3 = vpminq_u8(mn2, mn2);
            let mx1 = vpmaxq_u8(vmax, vmax);
            let mx2 = vpmaxq_u8(mx1, mx1);
            let mx3 = vpmaxq_u8(mx2, mx2);
            core::ptr::write_unaligned(
                dst_min.cast::<u16>(),
                vgetq_lane_u16::<0>(vreinterpretq_u16_u8(mn3)),
            );
            core::ptr::write_unaligned(
                dst_max.cast::<u16>(),
                vgetq_lane_u16::<0>(vreinterpretq_u16_u8(mx3)),
            );
        }
    }
}

#[inline(always)]
unsafe fn store_tile_means_neon<const TILE: usize>(sum_u16: uint16x8_t, dst_mean: *mut u8) {
    if TILE == 2 {
        unsafe {
            let m8 = vrshrn_n_u16::<2>(sum_u16);
            vst1_u8(dst_mean, m8);
        }
    } else if TILE == 4 {
        unsafe {
            let sum32 = vpaddlq_u16(sum_u16);
            let m16 = vrshrn_n_u32::<4>(sum32);
            let m8 = vmovn_u16(vcombine_u16(m16, m16));
            core::ptr::write_unaligned(
                dst_mean.cast::<u32>(),
                vget_lane_u64::<0>(vreinterpret_u64_u8(m8)) as u32,
            );
        }
    } else {
        unsafe {
            let sum32 = vpaddlq_u16(sum_u16);
            let sum64 = vpaddlq_u32(sum32);
            let lo = ((vgetq_lane_u64::<0>(sum64) + 32) >> 6) as u8;
            let hi = ((vgetq_lane_u64::<1>(sum64) + 32) >> 6) as u8;
            *dst_mean = lo;
            *dst_mean.add(1) = hi;
        }
    }
}

pub(super) unsafe fn reduce_full_tile_rows_stats_neon<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    let tiles_per_vec = 16 / TILE;
    let mut row_min_v = unsafe { vdupq_n_u8(u8::MAX) };
    let mut row_max_v = unsafe { vdupq_n_u8(0) };
    let mut x = 0usize;
    let mut tx = 0usize;
    while x + 16 <= width {
        unsafe {
            let v0 = vld1q_u8(rows[0].as_ptr().add(x));
            let mut vmin = v0;
            let mut vmax = v0;
            if need_mean {
                let mut sum_u16 = vpaddlq_u8(v0);
                for row in &rows[1..TILE] {
                    let v = vld1q_u8(row.as_ptr().add(x));
                    vmin = vminq_u8(vmin, v);
                    vmax = vmaxq_u8(vmax, v);
                    sum_u16 = vpadalq_u8(sum_u16, v);
                }
                store_tile_means_neon::<TILE>(sum_u16, raw_mean.as_mut_ptr().add(tx));
            } else {
                for row in &rows[1..TILE] {
                    let v = vld1q_u8(row.as_ptr().add(x));
                    vmin = vminq_u8(vmin, v);
                    vmax = vmaxq_u8(vmax, v);
                }
            }
            row_min_v = vminq_u8(row_min_v, vmin);
            row_max_v = vmaxq_u8(row_max_v, vmax);
            reduce_tile_minmax_neon::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 16;
        tx += tiles_per_vec;
    }
    unsafe { (tx, vminvq_u8(row_min_v), vmaxvq_u8(row_max_v)) }
}

/// How far ahead of the row it reads [`box2_tile_row_stats_neon`] has the
/// source brought in.
#[cfg(target_arch = "aarch64")]
const PREFETCH_BYTES: usize = 10_240;

/// Starts loading the cache line at `p + offset` bytes into the L2 cache. A
/// hint only: it never faults and changes no result.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
pub(super) fn prefetch(p: *const u8, offset: usize) {
    // SAFETY: `prfm` only hints the cache; it reads and writes no memory
    // architecturally and cannot fault.
    unsafe {
        core::arch::asm!(
            "prfm pldl2keep, [{0}, {1}]",
            in(reg) p,
            in(reg) offset,
            options(nostack, preserves_flags, readonly)
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn box2_tile_row_stats_neon<const TILE: usize>(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    let tiles_per_vec = 16 / TILE;
    let mut row_min_v = unsafe { vdupq_n_u8(u8::MAX) };
    let mut row_max_v = unsafe { vdupq_n_u8(0) };

    #[inline(always)]
    unsafe fn box2_16_neon(top: *const u8, bot: *const u8) -> uint8x16_t {
        unsafe {
            let s0 = vpadalq_u8(vpaddlq_u8(vld1q_u8(top)), vld1q_u8(bot));
            let s1 = vpadalq_u8(vpaddlq_u8(vld1q_u8(top.add(16))), vld1q_u8(bot.add(16)));
            vcombine_u8(vrshrn_n_u16::<2>(s0), vrshrn_n_u16::<2>(s1))
        }
    }

    let mut x = 0usize;
    let mut tx = 0usize;
    let src_base = src_data.as_ptr();
    let dst_base = ring_slot.as_mut_ptr();
    // The source rows a later tile row reads, on their way to the L2 cache
    // while this one is computed: `2 * TILE` streams that each end with the
    // row are too short for the hardware prefetcher to get ahead on. Ten to
    // fifteen kilobytes ahead measured best on a Cortex-A76 (frames of 1280
    // to 3840 pixels a row).
    #[cfg(target_arch = "aarch64")]
    let ahead: [usize; 16] = {
        let tiles = (PREFETCH_BYTES / (2 * TILE * src_stride).max(1)).clamp(1, 2);
        let first = 2 * (y0 + tiles * TILE);
        core::array::from_fn(|r| (first + r) * src_stride)
    };
    while x + 16 <= width {
        unsafe {
            let sx = x * 2;
            let s0 = (y0 * 2) * src_stride + sx;
            #[cfg(target_arch = "aarch64")]
            if sx.is_multiple_of(64) {
                let line = src_base.wrapping_add(sx);
                for &row in &ahead[..2 * TILE] {
                    prefetch(line, row);
                }
            }
            let v0 = box2_16_neon(src_base.add(s0), src_base.add(s0 + src_stride));
            vst1q_u8(dst_base.add(x), v0);
            let mut vmin = v0;
            let mut vmax = v0;
            if need_mean {
                let mut sum_u16 = vpaddlq_u8(v0);
                for r in 1..TILE {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_16_neon(src_base.add(sr), src_base.add(sr + src_stride));
                    vst1q_u8(dst_base.add(r * ring_stride + x), vr);
                    vmin = vminq_u8(vmin, vr);
                    vmax = vmaxq_u8(vmax, vr);
                    sum_u16 = vpadalq_u8(sum_u16, vr);
                }
                store_tile_means_neon::<TILE>(sum_u16, raw_mean.as_mut_ptr().add(tx));
            } else {
                for r in 1..TILE {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_16_neon(src_base.add(sr), src_base.add(sr + src_stride));
                    vst1q_u8(dst_base.add(r * ring_stride + x), vr);
                    vmin = vminq_u8(vmin, vr);
                    vmax = vmaxq_u8(vmax, vr);
                }
            }
            row_min_v = vminq_u8(row_min_v, vmin);
            row_max_v = vmaxq_u8(row_max_v, vmax);
            reduce_tile_minmax_neon::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 16;
        tx += tiles_per_vec;
    }

    let row_min = unsafe { vminvq_u8(row_min_v) };
    let row_max = unsafe { vmaxvq_u8(row_max_v) };
    super::box2_tile_row_stats_tail::<TILE>(
        src_data,
        src_stride,
        width,
        y0,
        x,
        tx,
        ring_slot,
        ring_stride,
        raw_min,
        raw_max,
        raw_mean,
        need_mean,
        row_min,
        row_max,
    )
}

pub(super) unsafe fn threshold_row_inv_neon<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    run_start: &mut usize,
    writer: &mut ReservedRowRuns<'_>,
) -> usize {
    const NO_RUN: usize = usize::MAX;
    let idx_arr: [u8; 16] = if TILE == 2 {
        [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]
    } else if TILE == 4 {
        [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]
    } else {
        [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1]
    };
    let idx = unsafe { vld1q_u8(idx_arr.as_ptr()) };
    let bit_weights_arr: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bit_weights = unsafe { vld1q_u8(bit_weights_arr.as_ptr()) };
    let tiles_per_vec = 16 / TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    let row_ptr = row.as_ptr();
    let cut_ptr = cut.as_ptr();
    #[cfg(target_arch = "aarch64")]
    if TILE <= 4 && width >= 64 {
        let mut flips = writer.flips(*run_start);
        while x + 64 <= width {
            // SAFETY: the 64 pixels and their `64 / TILE` cutoffs are in
            // their rows, and the words follow each other from lane 0 on.
            unsafe {
                let (cut01, cut23, any);
                if TILE == 2 {
                    cut01 = vld1q_u8(cut_ptr.add(tx));
                    cut23 = vld1q_u8(cut_ptr.add(tx + 16));
                    any = vorrq_u8(cut01, cut23);
                } else {
                    any = vld1q_u8(cut_ptr.add(tx));
                    cut01 = vzip1q_u8(any, any);
                    cut23 = vzip2q_u8(any, any);
                }
                // Flat tiles (cutoff 0) hold no foreground.
                let bits = if vmaxvq_u8(any) == 0 {
                    0
                } else {
                    let cut0 = vzip1q_u8(cut01, cut01);
                    let cut1 = vzip2q_u8(cut01, cut01);
                    let cut2 = vzip1q_u8(cut23, cut23);
                    let cut3 = vzip2q_u8(cut23, cut23);
                    let w0 = vandq_u8(vcltq_u8(vld1q_u8(row_ptr.add(x)), cut0), bit_weights);
                    let w1 = vandq_u8(vcltq_u8(vld1q_u8(row_ptr.add(x + 16)), cut1), bit_weights);
                    let w2 = vandq_u8(vcltq_u8(vld1q_u8(row_ptr.add(x + 32)), cut2), bit_weights);
                    let w3 = vandq_u8(vcltq_u8(vld1q_u8(row_ptr.add(x + 48)), cut3), bit_weights);
                    let p01 = vpaddq_u8(w0, w1);
                    let p23 = vpaddq_u8(w2, w3);
                    let p0123 = vpaddq_u8(p01, p23);
                    let packed = vpaddq_u8(p0123, p0123);
                    vgetq_lane_u64::<0>(vreinterpretq_u64_u8(packed))
                };
                flips.word(bits, x);
            }
            x += 64;
            tx += 64 / TILE;
        }
        *run_start = writer.close_flips(flips);
    }
    while x + 16 <= width {
        let cut_word = if TILE == 2 {
            unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u64>()) }
        } else if TILE == 4 {
            u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u32>()) })
        } else {
            u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u16>()) })
        };
        if cut_word == 0 {
            if *run_start != NO_RUN {
                writer.push(RowRun {
                    start_x: *run_start as u16,
                    end_x: x as u16,
                });
                *run_start = NO_RUN;
            }
        } else {
            unsafe {
                let cut_raw = vreinterpretq_u8_u64(vdupq_n_u64(cut_word));
                let cut_v = vqtbl1q_u8(cut_raw, idx);
                let px_v = vld1q_u8(row_ptr.add(x));
                let mask = vcltq_u8(px_v, cut_v);
                let weighted = vandq_u8(mask, bit_weights);
                let lo = u64::from(vaddv_u8(vget_low_u8(weighted)));
                let hi = u64::from(vaddv_u8(vget_high_u8(weighted)));
                let bits = lo | (hi << 8);
                append_bit_runs_reserved_u64(bits, 16, x, run_start, writer);
            }
        }
        x += 16;
        tx += tiles_per_vec;
    }
    x
}
