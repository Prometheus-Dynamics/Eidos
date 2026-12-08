//! AArch64 NEON SIMD microkernels for `eidos-ml` (baseline ARMv8.0-A NEON).
//!
//! Provides:
//! - `4x4` and `1x4` register-blocked INT8 raw dot products (`vmull_s8` + `vpadalq_s16`)
//! - `4x4` and `1x4` register-blocked F32 dot products (`vfmaq_f32`)
//! - Contiguous-channel `depthwise_conv2d` for `depth_multiplier == 1` (`i8` & `f32`)

#![cfg(all(feature = "neon", target_arch = "aarch64"))]
#![allow(unsafe_code)]

use core::arch::aarch64::{
    vaddlvq_s16, vaddvq_f32, vaddvq_s32, vdotq_s32, vdupq_n_f32, vdupq_n_s16, vdupq_n_s32,
    vfmaq_f32, vget_high_s8, vget_high_s16, vget_low_s8, vget_low_s16, vld1_s8, vld1q_f32,
    vld1q_s8, vmlal_s16, vmovl_s8, vmull_s8, vpadalq_s16, vst1q_f32, vst1q_s32, vsubq_s16,
};

#[inline(always)]
fn has_dotprod() -> bool {
    #[cfg(target_feature = "dotprod")]
    {
        true
    }
    #[cfg(all(not(target_feature = "dotprod"), feature = "std"))]
    {
        std::arch::is_aarch64_feature_detected!("dotprod")
    }
    #[cfg(all(not(target_feature = "dotprod"), not(feature = "std")))]
    {
        false
    }
}

#[target_feature(enable = "dotprod")]
unsafe fn dot_i8_raw_sdot(a: &[i8], b: &[i8]) -> i32 {
    let n = a.len();
    let chunks = n / 16;
    // SAFETY: `chunks * 16 <= n = a.len() = b.len()`.
    let mut total = unsafe {
        let mut acc = vdupq_n_s32(0);
        let pa = a.as_ptr();
        let pb = b.as_ptr();
        for c in 0..chunks {
            let va = vld1q_s8(pa.add(c * 16));
            let vb = vld1q_s8(pb.add(c * 16));
            acc = vdotq_s32(acc, va, vb);
        }
        vaddvq_s32(acc)
    };
    for i in (chunks * 16)..n {
        total += i32::from(a[i]) * i32::from(b[i]);
    }
    total
}

#[target_feature(enable = "dotprod")]
unsafe fn dot_i8_raw_1x4_sdot(a: &[i8], b: [&[i8]; 4], out: &mut [i32; 4]) {
    let n = a.len();
    let chunks = n / 16;
    // SAFETY: all 5 slices have length `n >= chunks * 16`.
    unsafe {
        let mut acc0 = vdupq_n_s32(0);
        let mut acc1 = vdupq_n_s32(0);
        let mut acc2 = vdupq_n_s32(0);
        let mut acc3 = vdupq_n_s32(0);
        let pa = a.as_ptr();
        let pb0 = b[0].as_ptr();
        let pb1 = b[1].as_ptr();
        let pb2 = b[2].as_ptr();
        let pb3 = b[3].as_ptr();
        for k in 0..chunks {
            let off = k * 16;
            let va = vld1q_s8(pa.add(off));
            acc0 = vdotq_s32(acc0, va, vld1q_s8(pb0.add(off)));
            acc1 = vdotq_s32(acc1, va, vld1q_s8(pb1.add(off)));
            acc2 = vdotq_s32(acc2, va, vld1q_s8(pb2.add(off)));
            acc3 = vdotq_s32(acc3, va, vld1q_s8(pb3.add(off)));
        }
        out[0] += vaddvq_s32(acc0);
        out[1] += vaddvq_s32(acc1);
        out[2] += vaddvq_s32(acc2);
        out[3] += vaddvq_s32(acc3);
    }
    for i in (chunks * 16)..n {
        let av = i32::from(a[i]);
        out[0] += av * i32::from(b[0][i]);
        out[1] += av * i32::from(b[1][i]);
        out[2] += av * i32::from(b[2][i]);
        out[3] += av * i32::from(b[3][i]);
    }
}

#[target_feature(enable = "dotprod")]
unsafe fn dot_i8_raw_4x4_sdot(a: [&[i8]; 4], b: [&[i8]; 4], out: &mut [[i32; 4]; 4]) {
    let n = a[0].len();
    let chunks = n / 16;
    // SAFETY: all 8 slices have length `n >= chunks * 16`.
    unsafe {
        let zero = vdupq_n_s32(0);
        let mut acc = [[zero; 4]; 4];
        let pa = [a[0].as_ptr(), a[1].as_ptr(), a[2].as_ptr(), a[3].as_ptr()];
        let pb = [b[0].as_ptr(), b[1].as_ptr(), b[2].as_ptr(), b[3].as_ptr()];
        for k in 0..chunks {
            let off = k * 16;
            let va = [
                vld1q_s8(pa[0].add(off)),
                vld1q_s8(pa[1].add(off)),
                vld1q_s8(pa[2].add(off)),
                vld1q_s8(pa[3].add(off)),
            ];
            let vb = [
                vld1q_s8(pb[0].add(off)),
                vld1q_s8(pb[1].add(off)),
                vld1q_s8(pb[2].add(off)),
                vld1q_s8(pb[3].add(off)),
            ];
            for r in 0..4 {
                for c in 0..4 {
                    acc[r][c] = vdotq_s32(acc[r][c], va[r], vb[c]);
                }
            }
        }
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += vaddvq_s32(acc[r][c]);
            }
        }
    }
    for i in (chunks * 16)..n {
        let av = [
            i32::from(a[0][i]),
            i32::from(a[1][i]),
            i32::from(a[2][i]),
            i32::from(a[3][i]),
        ];
        let bv = [
            i32::from(b[0][i]),
            i32::from(b[1][i]),
            i32::from(b[2][i]),
            i32::from(b[3][i]),
        ];
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += av[r] * bv[c];
            }
        }
    }
}

use crate::ops::DepthwiseConv2dParams;
use crate::quant::{FixedMultiplier, multiply_by_quantized_multiplier};

#[inline]
pub(crate) fn dot_i8_offset_neon(a: &[i8], b: &[i8], a_zp: i32, b_zp: i32) -> i32 {
    let n = a.len();
    let chunks = n / 16;
    // sum (a - az)(b - bz) = sum(a*b) - az*sum(b) - bz*sum(a) + n*az*bz
    // SAFETY: pointer offsets stay strictly within `chunks * 16 <= n = a.len() = b.len()`,
    // and NEON is part of the mandatory aarch64 baseline ISA.
    let (sum_ab, sum_a, sum_b) = unsafe {
        let mut acc_ab = vdupq_n_s32(0);
        let mut s_a = 0i32;
        let mut s_b = 0i32;
        let pa = a.as_ptr();
        let pb = b.as_ptr();
        for c in 0..chunks {
            let va = vld1q_s8(pa.add(c * 16));
            let vb = vld1q_s8(pb.add(c * 16));
            let p_lo = vmull_s8(vget_low_s8(va), vget_low_s8(vb));
            let p_hi = vmull_s8(vget_high_s8(va), vget_high_s8(vb));
            acc_ab = vpadalq_s16(acc_ab, p_lo);
            acc_ab = vpadalq_s16(acc_ab, p_hi);
            if b_zp != 0 {
                s_a += vaddlvq_s16(vmovl_s8(vget_low_s8(va)))
                    + vaddlvq_s16(vmovl_s8(vget_high_s8(va)));
            }
            if a_zp != 0 {
                s_b += vaddlvq_s16(vmovl_s8(vget_low_s8(vb)))
                    + vaddlvq_s16(vmovl_s8(vget_high_s8(vb)));
            }
        }
        (vaddvq_s32(acc_ab), s_a, s_b)
    };
    let tail_start = chunks * 16;
    let mut total = sum_ab - a_zp * sum_b - b_zp * sum_a + (tail_start as i32) * a_zp * b_zp;
    if tail_start < n {
        total += crate::ops::dot_i8_offset_scalar(&a[tail_start..], &b[tail_start..], a_zp, b_zp);
    }
    total
}

/// Pure raw INT8 dot product `sum_k a[k] * b[k]` using ARMv8.2 `SDOT` when
/// available, or baseline NEON widening MACs (`vmull_s8` + `vpadalq_s16`).
#[inline]
pub(crate) fn dot_i8_raw_neon(a: &[i8], b: &[i8]) -> i32 {
    if has_dotprod() {
        // SAFETY: guarded by `has_dotprod()`.
        return unsafe { dot_i8_raw_sdot(a, b) };
    }
    let n = a.len();
    let chunks = n / 16;
    // SAFETY: `chunks * 16 <= n = a.len() = b.len()`.
    let mut total = unsafe {
        let mut acc = vdupq_n_s32(0);
        let pa = a.as_ptr();
        let pb = b.as_ptr();
        for c in 0..chunks {
            let va = vld1q_s8(pa.add(c * 16));
            let vb = vld1q_s8(pb.add(c * 16));
            acc = vpadalq_s16(acc, vmull_s8(vget_low_s8(va), vget_low_s8(vb)));
            acc = vpadalq_s16(acc, vmull_s8(vget_high_s8(va), vget_high_s8(vb)));
        }
        vaddvq_s32(acc)
    };
    for i in (chunks * 16)..n {
        total += i32::from(a[i]) * i32::from(b[i]);
    }
    total
}

/// 1x4 register-blocked raw INT8 dot product accumulating `a . b[0..4]` into `out`.
#[inline]
pub(crate) fn dot_i8_raw_1x4_neon(a: &[i8], b: [&[i8]; 4], out: &mut [i32; 4]) {
    let n = a.len();
    debug_assert_eq!(b[0].len(), n);
    debug_assert_eq!(b[1].len(), n);
    debug_assert_eq!(b[2].len(), n);
    debug_assert_eq!(b[3].len(), n);
    if has_dotprod() {
        // SAFETY: guarded by `has_dotprod()`.
        unsafe {
            dot_i8_raw_1x4_sdot(a, b, out);
        }
        return;
    }
    let chunks = n / 16;
    // SAFETY: all 5 slices have length `n >= chunks * 16`.
    unsafe {
        let mut acc0 = vdupq_n_s32(0);
        let mut acc1 = vdupq_n_s32(0);
        let mut acc2 = vdupq_n_s32(0);
        let mut acc3 = vdupq_n_s32(0);
        let pa = a.as_ptr();
        let pb0 = b[0].as_ptr();
        let pb1 = b[1].as_ptr();
        let pb2 = b[2].as_ptr();
        let pb3 = b[3].as_ptr();
        for k in 0..chunks {
            let off = k * 16;
            let va = vld1q_s8(pa.add(off));
            let va_lo = vget_low_s8(va);
            let va_hi = vget_high_s8(va);
            let vb0 = vld1q_s8(pb0.add(off));
            let vb1 = vld1q_s8(pb1.add(off));
            let vb2 = vld1q_s8(pb2.add(off));
            let vb3 = vld1q_s8(pb3.add(off));
            acc0 = vpadalq_s16(acc0, vmull_s8(va_lo, vget_low_s8(vb0)));
            acc0 = vpadalq_s16(acc0, vmull_s8(va_hi, vget_high_s8(vb0)));
            acc1 = vpadalq_s16(acc1, vmull_s8(va_lo, vget_low_s8(vb1)));
            acc1 = vpadalq_s16(acc1, vmull_s8(va_hi, vget_high_s8(vb1)));
            acc2 = vpadalq_s16(acc2, vmull_s8(va_lo, vget_low_s8(vb2)));
            acc2 = vpadalq_s16(acc2, vmull_s8(va_hi, vget_high_s8(vb2)));
            acc3 = vpadalq_s16(acc3, vmull_s8(va_lo, vget_low_s8(vb3)));
            acc3 = vpadalq_s16(acc3, vmull_s8(va_hi, vget_high_s8(vb3)));
        }
        out[0] += vaddvq_s32(acc0);
        out[1] += vaddvq_s32(acc1);
        out[2] += vaddvq_s32(acc2);
        out[3] += vaddvq_s32(acc3);
    }
    for i in (chunks * 16)..n {
        let av = i32::from(a[i]);
        out[0] += av * i32::from(b[0][i]);
        out[1] += av * i32::from(b[1][i]);
        out[2] += av * i32::from(b[2][i]);
        out[3] += av * i32::from(b[3][i]);
    }
}

/// 4x4 register-blocked raw INT8 dot product accumulating `a[r] . b[c]` into `out[r][c]`.
///
/// Uses ARMv8.2 hardware `SDOT` (`vdotq_s32`) when detected (4x throughput on
/// Cortex-A76 / RK3588 / Pi 5), or baseline NEON widening MACs (`vmull_s8` +
/// `vpadalq_s16`). Keeps all 16 accumulators live in NEON registers.
#[inline]
pub(crate) fn dot_i8_raw_4x4_neon(a: [&[i8]; 4], b: [&[i8]; 4], out: &mut [[i32; 4]; 4]) {
    let n = a[0].len();
    debug_assert_eq!(a[1].len(), n);
    debug_assert_eq!(a[2].len(), n);
    debug_assert_eq!(a[3].len(), n);
    debug_assert_eq!(b[0].len(), n);
    debug_assert_eq!(b[1].len(), n);
    debug_assert_eq!(b[2].len(), n);
    debug_assert_eq!(b[3].len(), n);
    if has_dotprod() {
        // SAFETY: guarded by `has_dotprod()`.
        unsafe {
            dot_i8_raw_4x4_sdot(a, b, out);
        }
        return;
    }
    let chunks = n / 16;
    // SAFETY: all 8 slices have length `n >= chunks * 16`.
    unsafe {
        let zero = vdupq_n_s32(0);
        let mut acc = [[zero; 4]; 4];
        let pa = [a[0].as_ptr(), a[1].as_ptr(), a[2].as_ptr(), a[3].as_ptr()];
        let pb = [b[0].as_ptr(), b[1].as_ptr(), b[2].as_ptr(), b[3].as_ptr()];
        for k in 0..chunks {
            let off = k * 16;
            let va0 = vld1q_s8(pa[0].add(off));
            let va1 = vld1q_s8(pa[1].add(off));
            let va2 = vld1q_s8(pa[2].add(off));
            let va3 = vld1q_s8(pa[3].add(off));
            let vb0 = vld1q_s8(pb[0].add(off));
            let vb1 = vld1q_s8(pb[1].add(off));
            let vb2 = vld1q_s8(pb[2].add(off));
            let vb3 = vld1q_s8(pb[3].add(off));

            let alo = [
                vget_low_s8(va0),
                vget_low_s8(va1),
                vget_low_s8(va2),
                vget_low_s8(va3),
            ];
            let ahi = [
                vget_high_s8(va0),
                vget_high_s8(va1),
                vget_high_s8(va2),
                vget_high_s8(va3),
            ];
            let blo = [
                vget_low_s8(vb0),
                vget_low_s8(vb1),
                vget_low_s8(vb2),
                vget_low_s8(vb3),
            ];
            let bhi = [
                vget_high_s8(vb0),
                vget_high_s8(vb1),
                vget_high_s8(vb2),
                vget_high_s8(vb3),
            ];

            for r in 0..4 {
                for c in 0..4 {
                    acc[r][c] = vpadalq_s16(acc[r][c], vmull_s8(alo[r], blo[c]));
                    acc[r][c] = vpadalq_s16(acc[r][c], vmull_s8(ahi[r], bhi[c]));
                }
            }
        }
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += vaddvq_s32(acc[r][c]);
            }
        }
    }
    for i in (chunks * 16)..n {
        let av = [
            i32::from(a[0][i]),
            i32::from(a[1][i]),
            i32::from(a[2][i]),
            i32::from(a[3][i]),
        ];
        let bv = [
            i32::from(b[0][i]),
            i32::from(b[1][i]),
            i32::from(b[2][i]),
            i32::from(b[3][i]),
        ];
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += av[r] * bv[c];
            }
        }
    }
}

/// 1x4 register-blocked F32 dot product using NEON `vfmaq_f32`.
#[inline]
pub(crate) fn dot_f32_1x4_neon(a: &[f32], b: [&[f32]; 4], out: &mut [f32; 4]) {
    let n = a.len();
    debug_assert_eq!(b[0].len(), n);
    debug_assert_eq!(b[1].len(), n);
    debug_assert_eq!(b[2].len(), n);
    debug_assert_eq!(b[3].len(), n);
    let chunks = n / 4;
    // SAFETY: all 5 slices have length `n >= chunks * 4`.
    unsafe {
        let mut acc0 = vdupq_n_f32(0.0);
        let mut acc1 = vdupq_n_f32(0.0);
        let mut acc2 = vdupq_n_f32(0.0);
        let mut acc3 = vdupq_n_f32(0.0);
        let pa = a.as_ptr();
        let pb0 = b[0].as_ptr();
        let pb1 = b[1].as_ptr();
        let pb2 = b[2].as_ptr();
        let pb3 = b[3].as_ptr();
        for k in 0..chunks {
            let off = k * 4;
            let va = vld1q_f32(pa.add(off));
            acc0 = vfmaq_f32(acc0, va, vld1q_f32(pb0.add(off)));
            acc1 = vfmaq_f32(acc1, va, vld1q_f32(pb1.add(off)));
            acc2 = vfmaq_f32(acc2, va, vld1q_f32(pb2.add(off)));
            acc3 = vfmaq_f32(acc3, va, vld1q_f32(pb3.add(off)));
        }
        out[0] += vaddvq_f32(acc0);
        out[1] += vaddvq_f32(acc1);
        out[2] += vaddvq_f32(acc2);
        out[3] += vaddvq_f32(acc3);
    }
    for i in (chunks * 4)..n {
        let av = a[i];
        out[0] += av * b[0][i];
        out[1] += av * b[1][i];
        out[2] += av * b[2][i];
        out[3] += av * b[3][i];
    }
}

/// 4x4 register-blocked F32 dot product using NEON `vfmaq_f32`.
#[inline]
pub(crate) fn dot_f32_4x4_neon(a: [&[f32]; 4], b: [&[f32]; 4], out: &mut [[f32; 4]; 4]) {
    let n = a[0].len();
    debug_assert_eq!(a[1].len(), n);
    debug_assert_eq!(a[2].len(), n);
    debug_assert_eq!(a[3].len(), n);
    debug_assert_eq!(b[0].len(), n);
    debug_assert_eq!(b[1].len(), n);
    debug_assert_eq!(b[2].len(), n);
    debug_assert_eq!(b[3].len(), n);
    let chunks = n / 4;
    // SAFETY: all 8 slices have length `n >= chunks * 4`.
    unsafe {
        let zero = vdupq_n_f32(0.0);
        let mut acc = [[zero; 4]; 4];
        let pa = [a[0].as_ptr(), a[1].as_ptr(), a[2].as_ptr(), a[3].as_ptr()];
        let pb = [b[0].as_ptr(), b[1].as_ptr(), b[2].as_ptr(), b[3].as_ptr()];
        for k in 0..chunks {
            let off = k * 4;
            let va = [
                vld1q_f32(pa[0].add(off)),
                vld1q_f32(pa[1].add(off)),
                vld1q_f32(pa[2].add(off)),
                vld1q_f32(pa[3].add(off)),
            ];
            let vb = [
                vld1q_f32(pb[0].add(off)),
                vld1q_f32(pb[1].add(off)),
                vld1q_f32(pb[2].add(off)),
                vld1q_f32(pb[3].add(off)),
            ];
            for r in 0..4 {
                for c in 0..4 {
                    acc[r][c] = vfmaq_f32(acc[r][c], va[r], vb[c]);
                }
            }
        }
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += vaddvq_f32(acc[r][c]);
            }
        }
    }
    for i in (chunks * 4)..n {
        let av = [a[0][i], a[1][i], a[2][i], a[3][i]];
        let bv = [b[0][i], b[1][i], b[2][i], b[3][i]];
        for r in 0..4 {
            for c in 0..4 {
                out[r][c] += av[r] * bv[c];
            }
        }
    }
}

/// Contiguous-channel NEON INT8 depthwise convolution (`depth_multiplier == 1`).
/// Processes 8 NHWC channels in parallel per `(oy, ox)` using `vsubq_s16` + `vmlal_s16`.
pub(crate) fn depthwise_conv2d_i8_dm1_neon(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &DepthwiseConv2dParams,
    output: &mut [i8],
) {
    debug_assert_eq!(p.depth_multiplier, 1);
    let c = p.in_c;
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    let single_mult = multipliers.len() == 1;
    let v_in_zp = unsafe { vdupq_n_s16(p.in_zp as i16) };
    let v_w_zp = unsafe { vdupq_n_s16(p.weight_zp as i16) };

    for oy in 0..p.out_h {
        let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * c;

            let mut ic = 0usize;
            while ic + 8 <= c {
                let mut acc_buf = [0i32; 8];
                if let Some(b) = bias {
                    acc_buf.copy_from_slice(&b[ic..ic + 8]);
                }
                // SAFETY: `ic + 8 <= c`, `iy < in_h`, `ix < in_w`, `ky < k_h`, `kx < k_w`.
                unsafe {
                    let mut acc_lo = core::arch::aarch64::vld1q_s32(acc_buf.as_ptr());
                    let mut acc_hi = core::arch::aarch64::vld1q_s32(acc_buf.as_ptr().add(4));
                    for ky in 0..p.k_h {
                        let iy = iy_origin + ky as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        let iy_off = (iy as usize) * p.in_w;
                        let w_ky_off = ky * p.k_w;
                        for kx in 0..p.k_w {
                            let ix = ix_origin + kx as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            let in_off = (iy_off + ix as usize) * c + ic;
                            let w_off = (w_ky_off + kx) * c + ic;
                            let vin =
                                vsubq_s16(vmovl_s8(vld1_s8(input.as_ptr().add(in_off))), v_in_zp);
                            let vw =
                                vsubq_s16(vmovl_s8(vld1_s8(weights.as_ptr().add(w_off))), v_w_zp);
                            acc_lo = vmlal_s16(acc_lo, vget_low_s16(vin), vget_low_s16(vw));
                            acc_hi = vmlal_s16(acc_hi, vget_high_s16(vin), vget_high_s16(vw));
                        }
                    }
                    vst1q_s32(acc_buf.as_mut_ptr(), acc_lo);
                    vst1q_s32(acc_buf.as_mut_ptr().add(4), acc_hi);
                }
                for k in 0..8 {
                    let mult = if single_mult {
                        multipliers[0]
                    } else {
                        multipliers[ic + k]
                    };
                    let scaled = multiply_by_quantized_multiplier(acc_buf[k], mult);
                    output[out_base + ic + k] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                }
                ic += 8;
            }
            while ic < c {
                let mut acc = bias.map_or(0, |b| b[ic]);
                for ky in 0..p.k_h {
                    let iy = iy_origin + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    let iy = iy as usize;
                    for kx in 0..p.k_w {
                        let ix = ix_origin + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let ix = ix as usize;
                        let in_v = i32::from(input[(iy * p.in_w + ix) * c + ic]) - p.in_zp;
                        let w_v = i32::from(weights[(ky * p.k_w + kx) * c + ic]) - p.weight_zp;
                        acc += in_v * w_v;
                    }
                }
                let mult = if single_mult {
                    multipliers[0]
                } else {
                    multipliers[ic]
                };
                let scaled = multiply_by_quantized_multiplier(acc, mult);
                output[out_base + ic] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                ic += 1;
            }
        }
    }
}

/// Contiguous-channel NEON F32 depthwise convolution (`depth_multiplier == 1`).
pub(crate) fn depthwise_conv2d_f32_dm1_neon(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    p: &DepthwiseConv2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    debug_assert_eq!(p.depth_multiplier, 1);
    let c = p.in_c;
    for oy in 0..p.out_h {
        let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * c;

            let mut ic = 0usize;
            while ic + 4 <= c {
                let mut acc_buf = [0.0f32; 4];
                if let Some(b) = bias {
                    acc_buf.copy_from_slice(&b[ic..ic + 4]);
                }
                // SAFETY: `ic + 4 <= c` and spatial indices are bounds-checked.
                unsafe {
                    let mut acc = vld1q_f32(acc_buf.as_ptr());
                    for ky in 0..p.k_h {
                        let iy = iy_origin + ky as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        let iy_off = (iy as usize) * p.in_w;
                        let w_ky_off = ky * p.k_w;
                        for kx in 0..p.k_w {
                            let ix = ix_origin + kx as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            let in_off = (iy_off + ix as usize) * c + ic;
                            let w_off = (w_ky_off + kx) * c + ic;
                            acc = vfmaq_f32(
                                acc,
                                vld1q_f32(input.as_ptr().add(in_off)),
                                vld1q_f32(weights.as_ptr().add(w_off)),
                            );
                        }
                    }
                    vst1q_f32(acc_buf.as_mut_ptr(), acc);
                }
                for k in 0..4 {
                    output[out_base + ic + k] = acc_buf[k].clamp(act_min, act_max);
                }
                ic += 4;
            }
            while ic < c {
                let mut acc = bias.map_or(0.0, |b| b[ic]);
                for ky in 0..p.k_h {
                    let iy = iy_origin + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    let iy = iy as usize;
                    for kx in 0..p.k_w {
                        let ix = ix_origin + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        acc += input[(iy * p.in_w + ix as usize) * c + ic]
                            * weights[(ky * p.k_w + kx) * c + ic];
                    }
                }
                output[out_base + ic] = acc.clamp(act_min, act_max);
                ic += 1;
            }
        }
    }
}
