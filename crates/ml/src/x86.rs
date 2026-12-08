//! x86_64 AVX2 runtime-dispatched SIMD microkernels for `eidos-ml`.
//!
//! Uses `vpmovsxbw` + `vpmaddwd` (`_mm256_cvtepi8_epi16` + `_mm256_madd_epi16`)
//! to compute 16 INT8×INT8 → 8 INT32 MACs per iteration with zero horizontal
//! reductions inside the `k` loop (keeping all 16 accumulators in YMM registers
//! for `4x4` pointwise/conv2d blocking), plus 16-channel AVX2 depthwise conv2d.

#![cfg(all(target_arch = "x86_64", feature = "std"))]
#![allow(unsafe_code)]

use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi32, _mm_cvtsi128_si32, _mm_hadd_epi32, _mm_loadu_si128,
    _mm256_add_epi32, _mm256_castsi256_si128, _mm256_cvtepi8_epi16, _mm256_extracti128_si256,
    _mm256_madd_epi16, _mm256_set1_epi16, _mm256_setzero_si256, _mm256_storeu_si256,
    _mm256_sub_epi16,
};

use crate::ops::DepthwiseConv2dParams;
use crate::quant::{FixedMultiplier, multiply_by_quantized_multiplier};

#[inline(always)]
pub(crate) fn has_avx2() -> bool {
    std::arch::is_x86_feature_detected!("avx2")
}

#[inline]
pub(crate) fn dot_i8_raw_dispatch(a: &[i8], b: &[i8]) -> i32 {
    debug_assert!(has_avx2());
    // SAFETY: caller checks `has_avx2()`.
    unsafe { dot_i8_raw_avx2(a, b) }
}

#[inline]
pub(crate) fn dot_i8_raw_1x4_dispatch(a: &[i8], b: [&[i8]; 4], out: &mut [i32; 4]) {
    debug_assert!(has_avx2());
    // SAFETY: caller checks `has_avx2()`.
    unsafe { dot_i8_raw_1x4_avx2(a, b, out) }
}

#[inline]
pub(crate) fn dot_i8_raw_4x4_dispatch(a: [&[i8]; 4], b: [&[i8]; 4], out: &mut [[i32; 4]; 4]) {
    debug_assert!(has_avx2());
    // SAFETY: caller checks `has_avx2()`.
    unsafe { dot_i8_raw_4x4_avx2(a, b, out) }
}

#[inline]
pub(crate) fn depthwise_conv2d_i8_dm1_dispatch(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &DepthwiseConv2dParams,
    output: &mut [i8],
) {
    debug_assert!(has_avx2());
    // SAFETY: caller checks `has_avx2()`.
    unsafe { depthwise_conv2d_i8_dm1_avx2(input, weights, bias, multipliers, p, output) }
}

#[target_feature(enable = "avx2")]
#[inline]
unsafe fn hsum_epi32(v: __m256i) -> i32 {
    let hi: __m128i = _mm256_extracti128_si256::<1>(v);
    let lo: __m128i = _mm256_castsi256_si128(v);
    let sum128 = _mm_add_epi32(lo, hi);
    let sum64 = _mm_hadd_epi32(sum128, sum128);
    let sum32 = _mm_hadd_epi32(sum64, sum64);
    _mm_cvtsi128_si32(sum32)
}

#[target_feature(enable = "avx2")]
pub(crate) unsafe fn dot_i8_raw_avx2(a: &[i8], b: &[i8]) -> i32 {
    let n = a.len();
    let chunks = n / 16;
    // SAFETY: `chunks * 16 <= n = a.len() = b.len()`.
    let mut total = unsafe {
        let mut acc = _mm256_setzero_si256();
        let pa = a.as_ptr();
        let pb = b.as_ptr();
        for k in 0..chunks {
            let off = k * 16;
            let va = _mm256_cvtepi8_epi16(_mm_loadu_si128(pa.add(off).cast()));
            let vb = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb.add(off).cast()));
            acc = _mm256_add_epi32(acc, _mm256_madd_epi16(va, vb));
        }
        hsum_epi32(acc)
    };
    for i in (chunks * 16)..n {
        total += i32::from(a[i]) * i32::from(b[i]);
    }
    total
}

#[target_feature(enable = "avx2")]
pub(crate) unsafe fn dot_i8_raw_1x4_avx2(a: &[i8], b: [&[i8]; 4], out: &mut [i32; 4]) {
    let n = a.len();
    let chunks = n / 16;
    // SAFETY: all 5 slices have length `n >= chunks * 16`.
    unsafe {
        let mut acc0 = _mm256_setzero_si256();
        let mut acc1 = _mm256_setzero_si256();
        let mut acc2 = _mm256_setzero_si256();
        let mut acc3 = _mm256_setzero_si256();
        let pa = a.as_ptr();
        let pb0 = b[0].as_ptr();
        let pb1 = b[1].as_ptr();
        let pb2 = b[2].as_ptr();
        let pb3 = b[3].as_ptr();
        for k in 0..chunks {
            let off = k * 16;
            let va = _mm256_cvtepi8_epi16(_mm_loadu_si128(pa.add(off).cast()));
            let vb0 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb0.add(off).cast()));
            let vb1 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb1.add(off).cast()));
            let vb2 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb2.add(off).cast()));
            let vb3 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb3.add(off).cast()));
            acc0 = _mm256_add_epi32(acc0, _mm256_madd_epi16(va, vb0));
            acc1 = _mm256_add_epi32(acc1, _mm256_madd_epi16(va, vb1));
            acc2 = _mm256_add_epi32(acc2, _mm256_madd_epi16(va, vb2));
            acc3 = _mm256_add_epi32(acc3, _mm256_madd_epi16(va, vb3));
        }
        out[0] += hsum_epi32(acc0);
        out[1] += hsum_epi32(acc1);
        out[2] += hsum_epi32(acc2);
        out[3] += hsum_epi32(acc3);
    }
    for i in (chunks * 16)..n {
        let av = i32::from(a[i]);
        out[0] += av * i32::from(b[0][i]);
        out[1] += av * i32::from(b[1][i]);
        out[2] += av * i32::from(b[2][i]);
        out[3] += av * i32::from(b[3][i]);
    }
}

/// 4x4 register-blocked AVX2 INT8 dot product (`2x4` inner split to stay within
/// x86_64's 16 YMM registers with zero register spills!).
#[target_feature(enable = "avx2")]
pub(crate) unsafe fn dot_i8_raw_4x4_avx2(a: [&[i8]; 4], b: [&[i8]; 4], out: &mut [[i32; 4]; 4]) {
    let n = a[0].len();
    let chunks = n / 16;
    // x86_64 has 16 YMM registers: running two 2x4 passes keeps 8 accumulators +
    // 2 A vectors + 4 B vectors = 14 YMM registers live with ZERO stack spills.
    // SAFETY: all 8 slices have length `n >= chunks * 16`.
    unsafe {
        let pb = [b[0].as_ptr(), b[1].as_ptr(), b[2].as_ptr(), b[3].as_ptr()];
        for pair in 0..2 {
            let r0 = pair * 2;
            let r1 = r0 + 1;
            let pa0 = a[r0].as_ptr();
            let pa1 = a[r1].as_ptr();
            let mut c00 = _mm256_setzero_si256();
            let mut c01 = _mm256_setzero_si256();
            let mut c02 = _mm256_setzero_si256();
            let mut c03 = _mm256_setzero_si256();
            let mut c10 = _mm256_setzero_si256();
            let mut c11 = _mm256_setzero_si256();
            let mut c12 = _mm256_setzero_si256();
            let mut c13 = _mm256_setzero_si256();
            for k in 0..chunks {
                let off = k * 16;
                let va0 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pa0.add(off).cast()));
                let va1 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pa1.add(off).cast()));
                let vb0 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb[0].add(off).cast()));
                let vb1 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb[1].add(off).cast()));
                let vb2 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb[2].add(off).cast()));
                let vb3 = _mm256_cvtepi8_epi16(_mm_loadu_si128(pb[3].add(off).cast()));
                c00 = _mm256_add_epi32(c00, _mm256_madd_epi16(va0, vb0));
                c01 = _mm256_add_epi32(c01, _mm256_madd_epi16(va0, vb1));
                c02 = _mm256_add_epi32(c02, _mm256_madd_epi16(va0, vb2));
                c03 = _mm256_add_epi32(c03, _mm256_madd_epi16(va0, vb3));
                c10 = _mm256_add_epi32(c10, _mm256_madd_epi16(va1, vb0));
                c11 = _mm256_add_epi32(c11, _mm256_madd_epi16(va1, vb1));
                c12 = _mm256_add_epi32(c12, _mm256_madd_epi16(va1, vb2));
                c13 = _mm256_add_epi32(c13, _mm256_madd_epi16(va1, vb3));
            }
            out[r0][0] += hsum_epi32(c00);
            out[r0][1] += hsum_epi32(c01);
            out[r0][2] += hsum_epi32(c02);
            out[r0][3] += hsum_epi32(c03);
            out[r1][0] += hsum_epi32(c10);
            out[r1][1] += hsum_epi32(c11);
            out[r1][2] += hsum_epi32(c12);
            out[r1][3] += hsum_epi32(c13);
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

#[inline(always)]
fn channel_mult(mults: &[FixedMultiplier], oc: usize) -> FixedMultiplier {
    if mults.len() == 1 {
        mults[0]
    } else {
        mults[oc]
    }
}

/// AVX2 contiguous-channel INT8 depthwise convolution (`depth_multiplier == 1`,
/// `in_c >= 8`, `|in_zp|, |weight_zp| <= 1024`).
#[target_feature(enable = "avx2")]
pub(crate) unsafe fn depthwise_conv2d_i8_dm1_avx2(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &DepthwiseConv2dParams,
    output: &mut [i8],
) {
    use core::arch::x86_64::{_mm_loadl_epi64, _mm256_cvtepi16_epi32, _mm256_mullo_epi32};
    let c = p.in_c;
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    let in_zp_16 = _mm256_set1_epi16(p.in_zp as i16);
    let w_zp_16 = _mm256_set1_epi16(p.weight_zp as i16);
    let mut acc_buf = [0i32; 8];

    for oy in 0..p.out_h {
        let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * c;

            // Collect valid (input_offset, weight_offset) taps once per output pixel.
            let mut taps = [(0usize, 0usize); 25];
            let mut n_taps = 0usize;
            if p.k_h * p.k_w <= 25 {
                for ky in 0..p.k_h {
                    let iy = iy_origin + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    let iy_off = (iy as usize) * p.in_w;
                    let w_ky = ky * p.k_w;
                    for kx in 0..p.k_w {
                        let ix = ix_origin + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        taps[n_taps] = ((iy_off + ix as usize) * c, (w_ky + kx) * c);
                        n_taps += 1;
                    }
                }
            }

            let mut ic = 0usize;
            while ic + 8 <= c && p.k_h * p.k_w <= 25 {
                // SAFETY: `ic + 8 <= c`, and all tap offsets stay within `input`/`weights`.
                unsafe {
                    let mut acc = if let Some(b) = bias {
                        core::arch::x86_64::_mm256_loadu_si256(b.as_ptr().add(ic).cast())
                    } else {
                        _mm256_setzero_si256()
                    };
                    let in_ptr = input.as_ptr().add(ic);
                    let w_ptr = weights.as_ptr().add(ic);
                    for &(in_off, w_off) in &taps[..n_taps] {
                        let vi8 = _mm_loadl_epi64(in_ptr.add(in_off).cast());
                        let vw8 = _mm_loadl_epi64(w_ptr.add(w_off).cast());
                        let vi16 = _mm256_sub_epi16(_mm256_cvtepi8_epi16(vi8), in_zp_16);
                        let vw16 = _mm256_sub_epi16(_mm256_cvtepi8_epi16(vw8), w_zp_16);
                        let vi32 = _mm256_cvtepi16_epi32(_mm256_castsi256_si128(vi16));
                        let vw32 = _mm256_cvtepi16_epi32(_mm256_castsi256_si128(vw16));
                        acc = _mm256_add_epi32(acc, _mm256_mullo_epi32(vi32, vw32));
                    }
                    _mm256_storeu_si256(acc_buf.as_mut_ptr().cast(), acc);
                }
                let dst = &mut output[out_base + ic..][..8];
                for k in 0..8 {
                    let scaled = multiply_by_quantized_multiplier(
                        acc_buf[k],
                        channel_mult(multipliers, ic + k),
                    );
                    dst[k] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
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
                    let iy_off = (iy as usize) * p.in_w;
                    let w_ky = ky * p.k_w;
                    for kx in 0..p.k_w {
                        let ix = ix_origin + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let in_v = i32::from(input[(iy_off + ix as usize) * c + ic]) - p.in_zp;
                        let w_v = i32::from(weights[(w_ky + kx) * c + ic]) - p.weight_zp;
                        acc += in_v * w_v;
                    }
                }
                let scaled = multiply_by_quantized_multiplier(acc, channel_mult(multipliers, ic));
                output[out_base + ic] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                ic += 1;
            }
        }
    }
}
