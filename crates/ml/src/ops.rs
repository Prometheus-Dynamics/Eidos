//! Zero-allocation `#![no_std]` INT8 quantized and F32 neural network kernels.
//!
//! Layout convention throughout: **NHWC** (`[height, width, channels]`) matching
//! TFLite and EdgeTPU tensors. Weights follow TFLite conventions:
//! - `conv2d`: `[out_c, k_h, k_w, in_c]`
//! - `depthwise_conv2d`: `[k_h, k_w, out_c]` (with `out_c = in_c * depth_multiplier`,
//!   matching TFLite's `[1, k_h, k_w, out_c]`)
//! - `fully_connected`: `[out_c, in_c]`
//!
//! All INT8 kernels execute strictly in integer math with zero heap allocations
//! and zero `f64`, suitable for bare-metal `riscv32imafc` / Cortex-M MCUs and
//! optionally NEON-accelerated on aarch64.

use crate::quant::{FixedMultiplier, exp_f32, multiply_by_quantized_multiplier};

/// Convolution / pooling spatial parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conv2dParams {
    pub in_h: usize,
    pub in_w: usize,
    pub in_c: usize,
    pub out_h: usize,
    pub out_w: usize,
    pub out_c: usize,
    pub k_h: usize,
    pub k_w: usize,
    pub stride_h: usize,
    pub stride_w: usize,
    pub pad_h: usize,
    pub pad_w: usize,
    pub dilation_h: usize,
    pub dilation_w: usize,
    pub in_zp: i32,
    pub weight_zp: i32,
    pub out_zp: i32,
    pub act_min: i8,
    pub act_max: i8,
}

impl Conv2dParams {
    /// Computes output spatial dimensions for `VALID` or `SAME` padding.
    #[inline]
    pub const fn output_dim(
        in_dim: usize,
        k: usize,
        stride: usize,
        pad: usize,
        dil: usize,
    ) -> usize {
        let eff_k = (k - 1) * dil + 1;
        if in_dim + 2 * pad < eff_k {
            0
        } else {
            (in_dim + 2 * pad - eff_k) / stride + 1
        }
    }
}

/// Depthwise 2D convolution parameters (`out_c = in_c * depth_multiplier`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepthwiseConv2dParams {
    pub in_h: usize,
    pub in_w: usize,
    pub in_c: usize,
    pub out_h: usize,
    pub out_w: usize,
    pub depth_multiplier: usize,
    pub k_h: usize,
    pub k_w: usize,
    pub stride_h: usize,
    pub stride_w: usize,
    pub pad_h: usize,
    pub pad_w: usize,
    pub in_zp: i32,
    pub weight_zp: i32,
    pub out_zp: i32,
    pub act_min: i8,
    pub act_max: i8,
}

/// Pooling spatial parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pool2dParams {
    pub in_h: usize,
    pub in_w: usize,
    pub channels: usize,
    pub out_h: usize,
    pub out_w: usize,
    pub k_h: usize,
    pub k_w: usize,
    pub stride_h: usize,
    pub stride_w: usize,
    pub pad_h: usize,
    pub pad_w: usize,
    pub act_min: i8,
    pub act_max: i8,
}

/// Quantized element-wise Add parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddQuantParams {
    pub a_zp: i32,
    pub b_zp: i32,
    pub out_zp: i32,
    pub left_shift: u8,
    pub a_mult: FixedMultiplier,
    pub b_mult: FixedMultiplier,
    pub out_mult: FixedMultiplier,
    pub act_min: i8,
    pub act_max: i8,
}

/// Inner dot product `sum_i (a[i] - a_zp) * (b[i] - b_zp)` in `i32`.
/// Uses hardware NEON widening MACs on `aarch64` when `feature = "neon"` is enabled.
#[inline(always)]
pub fn dot_i8_offset(a: &[i8], b: &[i8], a_zp: i32, b_zp: i32) -> i32 {
    debug_assert_eq!(a.len(), b.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a.len() >= 16 {
            return crate::neon::dot_i8_offset_neon(a, b, a_zp, b_zp);
        }
    }
    dot_i8_offset_scalar(a, b, a_zp, b_zp)
}

#[inline(always)]
pub(crate) fn dot_i8_offset_scalar(a: &[i8], b: &[i8], a_zp: i32, b_zp: i32) -> i32 {
    let mut acc0 = 0i32;
    let mut acc1 = 0i32;
    let mut acc2 = 0i32;
    let mut acc3 = 0i32;
    let n = a.len();
    let mut i = 0usize;
    if b_zp == 0 {
        while i + 4 <= n {
            acc0 += (i32::from(a[i]) - a_zp) * i32::from(b[i]);
            acc1 += (i32::from(a[i + 1]) - a_zp) * i32::from(b[i + 1]);
            acc2 += (i32::from(a[i + 2]) - a_zp) * i32::from(b[i + 2]);
            acc3 += (i32::from(a[i + 3]) - a_zp) * i32::from(b[i + 3]);
            i += 4;
        }
        while i < n {
            acc0 += (i32::from(a[i]) - a_zp) * i32::from(b[i]);
            i += 1;
        }
    } else {
        while i + 4 <= n {
            acc0 += (i32::from(a[i]) - a_zp) * (i32::from(b[i]) - b_zp);
            acc1 += (i32::from(a[i + 1]) - a_zp) * (i32::from(b[i + 1]) - b_zp);
            acc2 += (i32::from(a[i + 2]) - a_zp) * (i32::from(b[i + 2]) - b_zp);
            acc3 += (i32::from(a[i + 3]) - a_zp) * (i32::from(b[i + 3]) - b_zp);
            i += 4;
        }
        while i < n {
            acc0 += (i32::from(a[i]) - a_zp) * (i32::from(b[i]) - b_zp);
            i += 1;
        }
    }
    acc0 + acc1 + acc2 + acc3
}

#[inline(always)]
fn sum_i8_slice(s: &[i8]) -> i32 {
    let mut acc0 = 0i32;
    let mut acc1 = 0i32;
    let mut acc2 = 0i32;
    let mut acc3 = 0i32;
    let n = s.len();
    let mut i = 0usize;
    while i + 4 <= n {
        acc0 += i32::from(s[i]);
        acc1 += i32::from(s[i + 1]);
        acc2 += i32::from(s[i + 2]);
        acc3 += i32::from(s[i + 3]);
        i += 4;
    }
    while i < n {
        acc0 += i32::from(s[i]);
        i += 1;
    }
    acc0 + acc1 + acc2 + acc3
}

#[inline(always)]
fn dot_i8_raw(a: &[i8], b: &[i8]) -> i32 {
    debug_assert_eq!(a.len(), b.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a.len() >= 16 {
            return crate::neon::dot_i8_raw_neon(a, b);
        }
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        if a.len() >= 16 && crate::x86::has_avx2() {
            return crate::x86::dot_i8_raw_dispatch(a, b);
        }
    }
    let mut acc0 = 0i32;
    let mut acc1 = 0i32;
    let mut acc2 = 0i32;
    let mut acc3 = 0i32;
    let n = a.len();
    let mut i = 0usize;
    while i + 4 <= n {
        acc0 += i32::from(i16::from(a[i]) * i16::from(b[i]));
        acc1 += i32::from(i16::from(a[i + 1]) * i16::from(b[i + 1]));
        acc2 += i32::from(i16::from(a[i + 2]) * i16::from(b[i + 2]));
        acc3 += i32::from(i16::from(a[i + 3]) * i16::from(b[i + 3]));
        i += 4;
    }
    while i < n {
        acc0 += i32::from(i16::from(a[i]) * i16::from(b[i]));
        i += 1;
    }
    acc0 + acc1 + acc2 + acc3
}

#[inline(always)]
fn dot_i8_raw_1x4(a: &[i8], b: [&[i8]; 4], out: &mut [i32; 4]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a.len() >= 16 {
            crate::neon::dot_i8_raw_1x4_neon(a, b, out);
            return;
        }
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        if a.len() >= 16 && crate::x86::has_avx2() {
            crate::x86::dot_i8_raw_1x4_dispatch(a, b, out);
            return;
        }
    }
    let n = a.len();
    let (b0, b1, b2, b3) = (&b[0][..n], &b[1][..n], &b[2][..n], &b[3][..n]);
    let mut acc0 = 0i32;
    let mut acc1 = 0i32;
    let mut acc2 = 0i32;
    let mut acc3 = 0i32;
    for k in 0..n {
        let av = i16::from(a[k]);
        acc0 += i32::from(av * i16::from(b0[k]));
        acc1 += i32::from(av * i16::from(b1[k]));
        acc2 += i32::from(av * i16::from(b2[k]));
        acc3 += i32::from(av * i16::from(b3[k]));
    }
    out[0] += acc0;
    out[1] += acc1;
    out[2] += acc2;
    out[3] += acc3;
}

#[inline(always)]
fn dot_i8_raw_4x4(a: [&[i8]; 4], b: [&[i8]; 4], out: &mut [[i32; 4]; 4]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a[0].len() >= 16 {
            crate::neon::dot_i8_raw_4x4_neon(a, b, out);
            return;
        }
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        if a[0].len() >= 16 && crate::x86::has_avx2() {
            crate::x86::dot_i8_raw_4x4_dispatch(a, b, out);
            return;
        }
    }
    let n = a[0].len();
    let (a0, a1, a2, a3) = (&a[0][..n], &a[1][..n], &a[2][..n], &a[3][..n]);
    let (b0, b1, b2, b3) = (&b[0][..n], &b[1][..n], &b[2][..n], &b[3][..n]);
    let mut acc = [[0i32; 4]; 4];
    for k in 0..n {
        let av = [
            i16::from(a0[k]),
            i16::from(a1[k]),
            i16::from(a2[k]),
            i16::from(a3[k]),
        ];
        let bv = [
            i16::from(b0[k]),
            i16::from(b1[k]),
            i16::from(b2[k]),
            i16::from(b3[k]),
        ];
        for r in 0..4 {
            for c in 0..4 {
                acc[r][c] += i32::from(av[r] * bv[c]);
            }
        }
    }
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] += acc[r][c];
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

/// Zero-allocation INT8 1x1 pointwise convolution (`NHWC`, weights `[out_c, in_c]`).
/// Uses L1-cache-blocked 64-pixel tiles with once-per-pixel hoisted input sums
/// (`sum_a`) and 4x4 output-channel x pixel register blocking (ARMv8.2 `SDOT` /
/// NEON widening MACs on AArch64, 16-byte vectorizable chunks on x86/RV32).
pub fn pointwise_conv2d_i8(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    pixels: usize,
    in_c: usize,
    out_c: usize,
    in_zp: i32,
    weight_zp: i32,
    out_zp: i32,
    act_min: i8,
    act_max: i8,
    output: &mut [i8],
) {
    const TILE_P: usize = 64;
    const TILE_OC: usize = 1024;
    let act_min_i = i32::from(act_min);
    let act_max_i = i32::from(act_max);
    let zp_const = (in_c as i32) * in_zp * weight_zp;

    let mut base_buf = [0i32; TILE_OC];
    let mut tile_row_adj = [0i32; TILE_P];

    let mut oc_tile_start = 0usize;
    while oc_tile_start < out_c {
        let oc_tile_len = (out_c - oc_tile_start).min(TILE_OC);
        for local_oc in 0..oc_tile_len {
            let oc = oc_tile_start + local_oc;
            let w_row = &weights[oc * in_c..(oc + 1) * in_c];
            let sum_b = if in_zp != 0 { sum_i8_slice(w_row) } else { 0 };
            base_buf[local_oc] = bias.map_or(0, |b| b[oc]) - in_zp * sum_b + zp_const;
        }

        let mut p_base = 0usize;
        while p_base < pixels {
            let tp = (pixels - p_base).min(TILE_P);
            if weight_zp != 0 {
                for i in 0..tp {
                    let in_row = &input[(p_base + i) * in_c..(p_base + i + 1) * in_c];
                    tile_row_adj[i] = weight_zp * sum_i8_slice(in_row);
                }
            } else {
                tile_row_adj[..tp].fill(0);
            }

            let mut local_oc = 0usize;
            while local_oc + 4 <= oc_tile_len {
                let oc = oc_tile_start + local_oc;
                let w = [
                    &weights[oc * in_c..(oc + 1) * in_c],
                    &weights[(oc + 1) * in_c..(oc + 2) * in_c],
                    &weights[(oc + 2) * in_c..(oc + 3) * in_c],
                    &weights[(oc + 3) * in_c..(oc + 4) * in_c],
                ];
                let base = [
                    base_buf[local_oc],
                    base_buf[local_oc + 1],
                    base_buf[local_oc + 2],
                    base_buf[local_oc + 3],
                ];
                let mults = [
                    channel_mult(multipliers, oc),
                    channel_mult(multipliers, oc + 1),
                    channel_mult(multipliers, oc + 2),
                    channel_mult(multipliers, oc + 3),
                ];

                let mut lp = 0usize;
                while lp + 4 <= tp {
                    let p = p_base + lp;
                    let a = [
                        &input[p * in_c..(p + 1) * in_c],
                        &input[(p + 1) * in_c..(p + 2) * in_c],
                        &input[(p + 2) * in_c..(p + 3) * in_c],
                        &input[(p + 3) * in_c..(p + 4) * in_c],
                    ];
                    let mut acc = [[0i32; 4]; 4];
                    dot_i8_raw_4x4(a, w, &mut acc);
                    for r in 0..4 {
                        let row_adj = tile_row_adj[lp + r];
                        let out_off = (p + r) * out_c + oc;
                        for c in 0..4 {
                            let val = acc[r][c] + base[c] - row_adj;
                            let scaled = multiply_by_quantized_multiplier(val, mults[c]);
                            output[out_off + c] =
                                (scaled + out_zp).clamp(act_min_i, act_max_i) as i8;
                        }
                    }
                    lp += 4;
                }
                while lp < tp {
                    let p = p_base + lp;
                    let a = &input[p * in_c..(p + 1) * in_c];
                    let mut acc = [0i32; 4];
                    dot_i8_raw_1x4(a, w, &mut acc);
                    let row_adj = tile_row_adj[lp];
                    let out_off = p * out_c + oc;
                    for c in 0..4 {
                        let val = acc[c] + base[c] - row_adj;
                        let scaled = multiply_by_quantized_multiplier(val, mults[c]);
                        output[out_off + c] = (scaled + out_zp).clamp(act_min_i, act_max_i) as i8;
                    }
                    lp += 1;
                }
                local_oc += 4;
            }

            while local_oc < oc_tile_len {
                let oc = oc_tile_start + local_oc;
                let w_row = &weights[oc * in_c..(oc + 1) * in_c];
                let base = base_buf[local_oc];
                let mult = channel_mult(multipliers, oc);
                for lp in 0..tp {
                    let p = p_base + lp;
                    let in_row = &input[p * in_c..(p + 1) * in_c];
                    let val = dot_i8_raw(in_row, w_row) + base - tile_row_adj[lp];
                    let scaled = multiply_by_quantized_multiplier(val, mult);
                    output[p * out_c + oc] = (scaled + out_zp).clamp(act_min_i, act_max_i) as i8;
                }
                local_oc += 1;
            }

            p_base += tp;
        }
        oc_tile_start += oc_tile_len;
    }
}

/// Zero-allocation INT8 2D convolution (`NHWC`, weights `[out_c, k_h, k_w, in_c]`).
/// Automatically dispatches `1x1` stride-1 unpadded convolutions to [`pointwise_conv2d_i8`],
/// and uses 4x4 interior pixel x output-channel blocking on general kernels.
pub fn conv2d_i8(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &Conv2dParams,
    output: &mut [i8],
) {
    if p.k_h == 1
        && p.k_w == 1
        && p.stride_h == 1
        && p.stride_w == 1
        && p.pad_h == 0
        && p.pad_w == 0
        && p.out_h == p.in_h
        && p.out_w == p.in_w
    {
        pointwise_conv2d_i8(
            input,
            weights,
            bias,
            multipliers,
            p.out_h * p.out_w,
            p.in_c,
            p.out_c,
            p.in_zp,
            p.weight_zp,
            p.out_zp,
            p.act_min,
            p.act_max,
            output,
        );
        return;
    }

    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    let filter_stride = p.k_h * p.k_w * p.in_c;
    let in_c = p.in_c;
    let out_c = p.out_c;
    let k_h_span = ((p.k_h - 1) * p.dilation_h) as isize;
    let k_w_span = ((p.k_w - 1) * p.dilation_w) as isize;
    let full_zp_const = (filter_stride as i32) * p.in_zp * p.weight_zp;
    let tap_zp_const = (in_c as i32) * p.in_zp * p.weight_zp;

    let mut oc = 0usize;
    while oc + 4 <= out_c {
        let w_oc = [
            oc * filter_stride,
            (oc + 1) * filter_stride,
            (oc + 2) * filter_stride,
            (oc + 3) * filter_stride,
        ];
        let mut bias4 = [0i32; 4];
        let mut base_full = [0i32; 4];
        let mut mults = [channel_mult(multipliers, oc); 4];
        for c in 0..4 {
            let b_val = bias.map_or(0, |b| b[oc + c]);
            bias4[c] = b_val;
            let sum_b_full = if p.in_zp != 0 {
                sum_i8_slice(&weights[w_oc[c]..w_oc[c] + filter_stride])
            } else {
                0
            };
            base_full[c] = b_val - p.in_zp * sum_b_full + full_zp_const;
            mults[c] = channel_mult(multipliers, oc + c);
        }

        for oy in 0..p.out_h {
            let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
            let y_interior = iy_origin >= 0 && iy_origin + k_h_span < p.in_h as isize;

            let mut ox = 0usize;
            while ox < p.out_w {
                let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
                let x4_interior = y_interior
                    && ox + 4 <= p.out_w
                    && ix0 >= 0
                    && ix0 + (3 * p.stride_w) as isize + k_w_span < p.in_w as isize;

                if x4_interior {
                    let mut acc = [[0i32; 4]; 4];
                    let mut sum_a = [0i32; 4];
                    for ky in 0..p.k_h {
                        let iy = (iy_origin + (ky * p.dilation_h) as isize) as usize;
                        let row_off = iy * p.in_w;
                        let w_ky = ky * p.k_w;
                        for kx in 0..p.k_w {
                            let ix_base = (ix0 + (kx * p.dilation_w) as isize) as usize;
                            let o0 = (row_off + ix_base) * in_c;
                            let o1 = (row_off + ix_base + p.stride_w) * in_c;
                            let o2 = (row_off + ix_base + 2 * p.stride_w) * in_c;
                            let o3 = (row_off + ix_base + 3 * p.stride_w) * in_c;
                            let a = [
                                &input[o0..o0 + in_c],
                                &input[o1..o1 + in_c],
                                &input[o2..o2 + in_c],
                                &input[o3..o3 + in_c],
                            ];
                            let tap = (w_ky + kx) * in_c;
                            let w = [
                                &weights[w_oc[0] + tap..w_oc[0] + tap + in_c],
                                &weights[w_oc[1] + tap..w_oc[1] + tap + in_c],
                                &weights[w_oc[2] + tap..w_oc[2] + tap + in_c],
                                &weights[w_oc[3] + tap..w_oc[3] + tap + in_c],
                            ];
                            dot_i8_raw_4x4(a, w, &mut acc);
                            if p.weight_zp != 0 {
                                for r in 0..4 {
                                    sum_a[r] += sum_i8_slice(a[r]);
                                }
                            }
                        }
                    }
                    for r in 0..4 {
                        let row_adj = p.weight_zp * sum_a[r];
                        let out_base = (oy * p.out_w + ox + r) * out_c + oc;
                        for c in 0..4 {
                            let val = acc[r][c] + base_full[c] - row_adj;
                            let scaled = multiply_by_quantized_multiplier(val, mults[c]);
                            output[out_base + c] =
                                (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                        }
                    }
                    ox += 4;
                } else {
                    let mut acc = bias4;
                    for ky in 0..p.k_h {
                        let iy = iy_origin + (ky * p.dilation_h) as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        let iy = iy as usize;
                        for kx in 0..p.k_w {
                            let ix = ix0 + (kx * p.dilation_w) as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            let ix = ix as usize;
                            let in_off = (iy * p.in_w + ix) * in_c;
                            let a = &input[in_off..in_off + in_c];
                            let tap = (ky * p.k_w + kx) * in_c;
                            let w = [
                                &weights[w_oc[0] + tap..w_oc[0] + tap + in_c],
                                &weights[w_oc[1] + tap..w_oc[1] + tap + in_c],
                                &weights[w_oc[2] + tap..w_oc[2] + tap + in_c],
                                &weights[w_oc[3] + tap..w_oc[3] + tap + in_c],
                            ];
                            dot_i8_raw_1x4(a, w, &mut acc);
                            let sa = if p.weight_zp != 0 {
                                p.weight_zp * sum_i8_slice(a)
                            } else {
                                0
                            };
                            for c in 0..4 {
                                let sb = if p.in_zp != 0 {
                                    p.in_zp * sum_i8_slice(w[c])
                                } else {
                                    0
                                };
                                acc[c] += tap_zp_const - sa - sb;
                            }
                        }
                    }
                    let out_base = (oy * p.out_w + ox) * out_c + oc;
                    for c in 0..4 {
                        let scaled = multiply_by_quantized_multiplier(acc[c], mults[c]);
                        output[out_base + c] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                    }
                    ox += 1;
                }
            }
        }
        oc += 4;
    }

    while oc < out_c {
        let w_oc = oc * filter_stride;
        let b_val = bias.map_or(0, |b| b[oc]);
        let mult = channel_mult(multipliers, oc);
        for oy in 0..p.out_h {
            let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
            for ox in 0..p.out_w {
                let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
                let mut acc = b_val;
                for ky in 0..p.k_h {
                    let iy = iy_origin + (ky * p.dilation_h) as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    let iy = iy as usize;
                    for kx in 0..p.k_w {
                        let ix = ix_origin + (kx * p.dilation_w) as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let ix = ix as usize;
                        let in_off = (iy * p.in_w + ix) * in_c;
                        let w_off = w_oc + (ky * p.k_w + kx) * in_c;
                        acc += dot_i8_offset(
                            &input[in_off..in_off + in_c],
                            &weights[w_off..w_off + in_c],
                            p.in_zp,
                            p.weight_zp,
                        );
                    }
                }
                let scaled = multiply_by_quantized_multiplier(acc, mult);
                output[(oy * p.out_w + ox) * out_c + oc] =
                    (scaled + p.out_zp).clamp(act_min, act_max) as i8;
            }
        }
        oc += 1;
    }
}

/// Zero-allocation INT8 depthwise 2D convolution (`NHWC`, weights `[k_h, k_w, out_c]`).
/// Uses contiguous-channel vectorizable loops (and AArch64 NEON when enabled) for `dm == 1`.
pub fn depthwise_conv2d_i8(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &DepthwiseConv2dParams,
    output: &mut [i8],
) {
    if p.depth_multiplier == 1 {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if p.in_c >= 8 && p.in_zp.abs() <= 1024 && p.weight_zp.abs() <= 1024 {
                crate::neon::depthwise_conv2d_i8_dm1_neon(
                    input,
                    weights,
                    bias,
                    multipliers,
                    p,
                    output,
                );
                return;
            }
        }
        #[cfg(all(target_arch = "x86_64", feature = "std"))]
        {
            if p.in_c >= 8
                && p.in_zp.abs() <= 1024
                && p.weight_zp.abs() <= 1024
                && crate::x86::has_avx2()
            {
                crate::x86::depthwise_conv2d_i8_dm1_dispatch(
                    input,
                    weights,
                    bias,
                    multipliers,
                    p,
                    output,
                );
                return;
            }
        }
        let c = p.in_c;
        let act_min = i32::from(p.act_min);
        let act_max = i32::from(p.act_max);
        let in_zp = p.in_zp;
        let weight_zp = p.weight_zp;
        for oy in 0..p.out_h {
            let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
            let y_interior_3x3 =
                p.k_h == 3 && p.k_w == 3 && iy_origin >= 0 && iy_origin + 2 < p.in_h as isize;
            for ox in 0..p.out_w {
                let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
                let out_base = (oy * p.out_w + ox) * c;

                if y_interior_3x3 && ix_origin >= 0 && ix_origin + 2 < p.in_w as isize {
                    let y0 = iy_origin as usize;
                    let x0 = ix_origin as usize;
                    let in_taps = [
                        (y0 * p.in_w + x0) * c,
                        (y0 * p.in_w + x0 + 1) * c,
                        (y0 * p.in_w + x0 + 2) * c,
                        ((y0 + 1) * p.in_w + x0) * c,
                        ((y0 + 1) * p.in_w + x0 + 1) * c,
                        ((y0 + 1) * p.in_w + x0 + 2) * c,
                        ((y0 + 2) * p.in_w + x0) * c,
                        ((y0 + 2) * p.in_w + x0 + 1) * c,
                        ((y0 + 2) * p.in_w + x0 + 2) * c,
                    ];
                    let mut ic = 0usize;
                    while ic + 16 <= c {
                        let mut acc = [0i32; 16];
                        if let Some(b) = bias {
                            acc.copy_from_slice(&b[ic..ic + 16]);
                        }
                        for (tap, &in_off) in in_taps.iter().enumerate() {
                            let in_s = &input[in_off + ic..][..16];
                            let w_s = &weights[tap * c + ic..][..16];
                            for k in 0..16 {
                                acc[k] +=
                                    (i32::from(in_s[k]) - in_zp) * (i32::from(w_s[k]) - weight_zp);
                            }
                        }
                        let dst = &mut output[out_base + ic..][..16];
                        for k in 0..16 {
                            let scaled = multiply_by_quantized_multiplier(
                                acc[k],
                                channel_mult(multipliers, ic + k),
                            );
                            dst[k] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                        }
                        ic += 16;
                    }
                    while ic < c {
                        let mut acc = bias.map_or(0, |b| b[ic]);
                        for (tap, &in_off) in in_taps.iter().enumerate() {
                            acc += (i32::from(input[in_off + ic]) - in_zp)
                                * (i32::from(weights[tap * c + ic]) - weight_zp);
                        }
                        let scaled =
                            multiply_by_quantized_multiplier(acc, channel_mult(multipliers, ic));
                        output[out_base + ic] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                        ic += 1;
                    }
                    continue;
                }

                let mut ic = 0usize;
                while ic + 8 <= c {
                    let mut acc = [0i32; 8];
                    if let Some(b) = bias {
                        acc.copy_from_slice(&b[ic..ic + 8]);
                    }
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
                            let in_s = &input[(iy_off + ix as usize) * c + ic..][..8];
                            let w_s = &weights[(w_ky_off + kx) * c + ic..][..8];
                            for k in 0..8 {
                                acc[k] +=
                                    (i32::from(in_s[k]) - in_zp) * (i32::from(w_s[k]) - weight_zp);
                            }
                        }
                    }
                    for k in 0..8 {
                        let scaled = multiply_by_quantized_multiplier(
                            acc[k],
                            channel_mult(multipliers, ic + k),
                        );
                        output[out_base + ic + k] =
                            (scaled + p.out_zp).clamp(act_min, act_max) as i8;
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
                            let in_v =
                                i32::from(input[(iy * p.in_w + ix as usize) * c + ic]) - in_zp;
                            let w_v = i32::from(weights[(ky * p.k_w + kx) * c + ic]) - weight_zp;
                            acc += in_v * w_v;
                        }
                    }
                    let scaled =
                        multiply_by_quantized_multiplier(acc, channel_mult(multipliers, ic));
                    output[out_base + ic] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                    ic += 1;
                }
            }
        }
        return;
    }

    let out_c = p.in_c * p.depth_multiplier;
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);

    for oy in 0..p.out_h {
        let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * out_c;
            for ic in 0..p.in_c {
                for m in 0..p.depth_multiplier {
                    let oc = ic * p.depth_multiplier + m;
                    let mut acc = bias.map_or(0, |b| b[oc]);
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
                            let in_v = i32::from(input[(iy * p.in_w + ix) * p.in_c + ic]) - p.in_zp;
                            let w_v =
                                i32::from(weights[(ky * p.k_w + kx) * out_c + oc]) - p.weight_zp;
                            acc += in_v * w_v;
                        }
                    }
                    let scaled =
                        multiply_by_quantized_multiplier(acc, channel_mult(multipliers, oc));
                    output[out_base + oc] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
                }
            }
        }
    }
}

/// Zero-allocation INT8 fully connected (dense) layer (`weights [out_c, in_c]`).
#[inline]
pub fn fully_connected_i8(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    batches: usize,
    in_c: usize,
    out_c: usize,
    in_zp: i32,
    weight_zp: i32,
    out_zp: i32,
    act_min: i8,
    act_max: i8,
    output: &mut [i8],
) {
    pointwise_conv2d_i8(
        input,
        weights,
        bias,
        multipliers,
        batches,
        in_c,
        out_c,
        in_zp,
        weight_zp,
        out_zp,
        act_min,
        act_max,
        output,
    );
}

/// Zero-allocation INT8 2D max pooling (`NHWC`).
pub fn max_pool2d_i8(input: &[i8], p: &Pool2dParams, output: &mut [i8]) {
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.channels;
            for c in 0..p.channels {
                let mut best = i8::MIN;
                for ky in 0..p.k_h {
                    let iy = iy0 + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    for kx in 0..p.k_w {
                        let ix = ix0 + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let v = input[(iy as usize * p.in_w + ix as usize) * p.channels + c];
                        if v > best {
                            best = v;
                        }
                    }
                }
                output[out_base + c] = best.clamp(p.act_min, p.act_max);
            }
        }
    }
}

/// Zero-allocation INT8 2D average pooling (`NHWC`, contiguous channel blocks).
pub fn avg_pool2d_i8(input: &[i8], p: &Pool2dParams, output: &mut [i8]) {
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    let ch = p.channels;
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        let y_lo = iy0.max(0) as usize;
        let y_hi = (iy0 + p.k_h as isize).min(p.in_h as isize).max(0) as usize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let x_lo = ix0.max(0) as usize;
            let x_hi = (ix0 + p.k_w as isize).min(p.in_w as isize).max(0) as usize;
            let count = ((y_hi - y_lo) * (x_hi - x_lo)) as i32;
            let out_base = (oy * p.out_w + ox) * ch;
            if count == 0 {
                let zero = 0i32.clamp(act_min, act_max) as i8;
                output[out_base..out_base + ch].fill(zero);
                continue;
            }
            let half = count / 2;
            let mut c = 0usize;
            while c + 16 <= ch {
                let mut sums = [0i32; 16];
                for iy in y_lo..y_hi {
                    let row_off = iy * p.in_w;
                    for ix in x_lo..x_hi {
                        let s = &input[(row_off + ix) * ch + c..][..16];
                        for k in 0..16 {
                            sums[k] += i32::from(s[k]);
                        }
                    }
                }
                let dst = &mut output[out_base + c..][..16];
                for k in 0..16 {
                    let s = sums[k];
                    let avg = if s >= 0 {
                        (s + half) / count
                    } else {
                        (s - half) / count
                    };
                    dst[k] = avg.clamp(act_min, act_max) as i8;
                }
                c += 16;
            }
            while c < ch {
                let mut sum = 0i32;
                for iy in y_lo..y_hi {
                    let row_off = iy * p.in_w;
                    for ix in x_lo..x_hi {
                        sum += i32::from(input[(row_off + ix) * ch + c]);
                    }
                }
                let avg = if sum >= 0 {
                    (sum + half) / count
                } else {
                    (sum - half) / count
                };
                output[out_base + c] = avg.clamp(act_min, act_max) as i8;
                c += 1;
            }
        }
    }
}

/// Zero-allocation INT8 ReLU (clamps values below `zero_point`).
#[inline]
pub fn relu_i8(input: &[i8], zero_point: i8, output: &mut [i8]) {
    for (&x, dst) in input.iter().zip(output.iter_mut()) {
        *dst = if x < zero_point { zero_point } else { x };
    }
}

/// Zero-allocation INT8 ReLU6 (clamps values into `[zero_point, six_quant]`).
#[inline]
pub fn relu6_i8(input: &[i8], zero_point: i8, six_quant: i8, output: &mut [i8]) {
    for (&x, dst) in input.iter().zip(output.iter_mut()) {
        *dst = x.clamp(zero_point, six_quant);
    }
}

/// Zero-allocation quantized INT8 element-wise Add (`output = a + b` with
/// rescaling to a shared intermediate scale, supporting broadcast when `b` is
/// shorter than `a` and `a.len() % b.len() == 0`).
pub fn add_i8(a: &[i8], b: &[i8], p: &AddQuantParams, output: &mut [i8]) {
    let shift = u32::from(p.left_shift.min(20));
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    let b_len = b.len().max(1);
    for (i, (&va, dst)) in a.iter().zip(output.iter_mut()).enumerate() {
        let vb = b[i % b_len];
        let shifted_a = (i32::from(va) - p.a_zp) << shift;
        let shifted_b = (i32::from(vb) - p.b_zp) << shift;
        let scaled_a = multiply_by_quantized_multiplier(shifted_a, p.a_mult);
        let scaled_b = multiply_by_quantized_multiplier(shifted_b, p.b_mult);
        let raw_sum = scaled_a.saturating_add(scaled_b);
        let out_v = multiply_by_quantized_multiplier(raw_sum, p.out_mult) + p.out_zp;
        *dst = out_v.clamp(act_min, act_max) as i8;
    }
}

/// Zero-allocation `#![no_std]` INT8 softmax across the last axis (`classes`
/// stride), writing TFLite standard INT8 probabilities (`scale = 1/256`,
/// `zero_point = -128`, range `[-128, 127]`).
pub fn softmax_i8(input: &[i8], input_scale: f32, classes: usize, output: &mut [i8]) {
    if classes == 0 {
        return;
    }
    let rows = input.len() / classes;
    for r in 0..rows {
        let src = &input[r * classes..(r + 1) * classes];
        let dst = &mut output[r * classes..(r + 1) * classes];
        let mut max_v = i8::MIN;
        for &v in src {
            if v > max_v {
                max_v = v;
            }
        }
        let mut sum = 0.0f32;
        for &v in src {
            let diff = (i32::from(v) - i32::from(max_v)) as f32 * input_scale;
            sum += exp_f32(diff);
        }
        let inv_sum = if sum > 0.0 { 1.0 / sum } else { 0.0 };
        for (&v, out) in src.iter().zip(dst.iter_mut()) {
            let diff = (i32::from(v) - i32::from(max_v)) as f32 * input_scale;
            let prob = exp_f32(diff) * inv_sum;
            let q = (prob * 256.0 + 0.5) as i32 - 128;
            *out = q.clamp(-128, 127) as i8;
        }
    }
}

// ---------------------------------------------------------------------------
// F32 Kernels (for F32 TFLite models on CPU / Raze)
// ---------------------------------------------------------------------------

#[inline(always)]
fn dot_f32_1x4(a: &[f32], b: [&[f32]; 4], out: &mut [f32; 4]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a.len() >= 4 {
            crate::neon::dot_f32_1x4_neon(a, b, out);
            return;
        }
    }
    let n = a.len();
    let (b0, b1, b2, b3) = (b[0], b[1], b[2], b[3]);
    let mut acc0 = 0.0f32;
    let mut acc1 = 0.0f32;
    let mut acc2 = 0.0f32;
    let mut acc3 = 0.0f32;
    for k in 0..n {
        let av = a[k];
        acc0 = acc0.algebraic_add(av.algebraic_mul(b0[k]));
        acc1 = acc1.algebraic_add(av.algebraic_mul(b1[k]));
        acc2 = acc2.algebraic_add(av.algebraic_mul(b2[k]));
        acc3 = acc3.algebraic_add(av.algebraic_mul(b3[k]));
    }
    out[0] = out[0].algebraic_add(acc0);
    out[1] = out[1].algebraic_add(acc1);
    out[2] = out[2].algebraic_add(acc2);
    out[3] = out[3].algebraic_add(acc3);
}

#[inline(always)]
fn dot_f32_4x4(a: [&[f32]; 4], b: [&[f32]; 4], out: &mut [[f32; 4]; 4]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if a[0].len() >= 4 {
            crate::neon::dot_f32_4x4_neon(a, b, out);
            return;
        }
    }
    let n = a[0].len();
    let mut acc = [[0.0f32; 4]; 4];
    for k in 0..n {
        let av = [a[0][k], a[1][k], a[2][k], a[3][k]];
        let bv = [b[0][k], b[1][k], b[2][k], b[3][k]];
        for r in 0..4 {
            for c in 0..4 {
                acc[r][c] = acc[r][c].algebraic_add(av[r].algebraic_mul(bv[c]));
            }
        }
    }
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = out[r][c].algebraic_add(acc[r][c]);
        }
    }
}

/// F32 1x1 pointwise convolution (`NHWC`, weights `[out_c, in_c]`) with 4x4 blocking.
pub fn pointwise_conv2d_f32(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    pixels: usize,
    in_c: usize,
    out_c: usize,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    let mut oc = 0usize;
    while oc + 4 <= out_c {
        let w = [
            &weights[oc * in_c..(oc + 1) * in_c],
            &weights[(oc + 1) * in_c..(oc + 2) * in_c],
            &weights[(oc + 2) * in_c..(oc + 3) * in_c],
            &weights[(oc + 3) * in_c..(oc + 4) * in_c],
        ];
        let b4 = [
            bias.map_or(0.0, |b| b[oc]),
            bias.map_or(0.0, |b| b[oc + 1]),
            bias.map_or(0.0, |b| b[oc + 2]),
            bias.map_or(0.0, |b| b[oc + 3]),
        ];
        let mut p = 0usize;
        while p + 4 <= pixels {
            let a = [
                &input[p * in_c..(p + 1) * in_c],
                &input[(p + 1) * in_c..(p + 2) * in_c],
                &input[(p + 2) * in_c..(p + 3) * in_c],
                &input[(p + 3) * in_c..(p + 4) * in_c],
            ];
            let mut acc = [b4; 4];
            dot_f32_4x4(a, w, &mut acc);
            for r in 0..4 {
                let out_off = (p + r) * out_c + oc;
                for c in 0..4 {
                    output[out_off + c] = acc[r][c].clamp(act_min, act_max);
                }
            }
            p += 4;
        }
        while p < pixels {
            let a = &input[p * in_c..(p + 1) * in_c];
            let mut acc = b4;
            dot_f32_1x4(a, w, &mut acc);
            let out_off = p * out_c + oc;
            for c in 0..4 {
                output[out_off + c] = acc[c].clamp(act_min, act_max);
            }
            p += 1;
        }
        oc += 4;
    }
    while oc < out_c {
        let w_row = &weights[oc * in_c..(oc + 1) * in_c];
        let b_val = bias.map_or(0.0, |b| b[oc]);
        for p in 0..pixels {
            let in_row = &input[p * in_c..(p + 1) * in_c];
            let mut acc = b_val;
            for ic in 0..in_c {
                acc += in_row[ic] * w_row[ic];
            }
            output[p * out_c + oc] = acc.clamp(act_min, act_max);
        }
        oc += 1;
    }
}

/// F32 2D convolution (`NHWC`, weights `[out_c, k_h, k_w, in_c]`).
/// Automatically dispatches `1x1` stride-1 unpadded convolutions to [`pointwise_conv2d_f32`].
pub fn conv2d_f32(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    p: &Conv2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    if p.k_h == 1
        && p.k_w == 1
        && p.stride_h == 1
        && p.stride_w == 1
        && p.pad_h == 0
        && p.pad_w == 0
        && p.out_h == p.in_h
        && p.out_w == p.in_w
    {
        pointwise_conv2d_f32(
            input,
            weights,
            bias,
            p.out_h * p.out_w,
            p.in_c,
            p.out_c,
            act_min,
            act_max,
            output,
        );
        return;
    }

    let filter_stride = p.k_h * p.k_w * p.in_c;
    let in_c = p.in_c;
    let out_c = p.out_c;
    let k_h_span = ((p.k_h - 1) * p.dilation_h) as isize;
    let k_w_span = ((p.k_w - 1) * p.dilation_w) as isize;

    let mut oc = 0usize;
    while oc + 4 <= out_c {
        let w_oc = [
            oc * filter_stride,
            (oc + 1) * filter_stride,
            (oc + 2) * filter_stride,
            (oc + 3) * filter_stride,
        ];
        let b4 = [
            bias.map_or(0.0, |b| b[oc]),
            bias.map_or(0.0, |b| b[oc + 1]),
            bias.map_or(0.0, |b| b[oc + 2]),
            bias.map_or(0.0, |b| b[oc + 3]),
        ];
        for oy in 0..p.out_h {
            let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
            let y_interior = iy0 >= 0 && iy0 + k_h_span < p.in_h as isize;
            let mut ox = 0usize;
            while ox < p.out_w {
                let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
                let x4_interior = y_interior
                    && ox + 4 <= p.out_w
                    && ix0 >= 0
                    && ix0 + (3 * p.stride_w) as isize + k_w_span < p.in_w as isize;
                if x4_interior {
                    let mut acc = [b4; 4];
                    for ky in 0..p.k_h {
                        let iy = (iy0 + (ky * p.dilation_h) as isize) as usize;
                        let row_off = iy * p.in_w;
                        let w_ky = ky * p.k_w;
                        for kx in 0..p.k_w {
                            let ix_base = (ix0 + (kx * p.dilation_w) as isize) as usize;
                            let o0 = (row_off + ix_base) * in_c;
                            let o1 = (row_off + ix_base + p.stride_w) * in_c;
                            let o2 = (row_off + ix_base + 2 * p.stride_w) * in_c;
                            let o3 = (row_off + ix_base + 3 * p.stride_w) * in_c;
                            let a = [
                                &input[o0..o0 + in_c],
                                &input[o1..o1 + in_c],
                                &input[o2..o2 + in_c],
                                &input[o3..o3 + in_c],
                            ];
                            let tap = (w_ky + kx) * in_c;
                            let w = [
                                &weights[w_oc[0] + tap..w_oc[0] + tap + in_c],
                                &weights[w_oc[1] + tap..w_oc[1] + tap + in_c],
                                &weights[w_oc[2] + tap..w_oc[2] + tap + in_c],
                                &weights[w_oc[3] + tap..w_oc[3] + tap + in_c],
                            ];
                            dot_f32_4x4(a, w, &mut acc);
                        }
                    }
                    for r in 0..4 {
                        let out_base = (oy * p.out_w + ox + r) * out_c + oc;
                        for c in 0..4 {
                            output[out_base + c] = acc[r][c].clamp(act_min, act_max);
                        }
                    }
                    ox += 4;
                } else {
                    let mut acc = b4;
                    for ky in 0..p.k_h {
                        let iy = iy0 + (ky * p.dilation_h) as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        let iy = iy as usize;
                        for kx in 0..p.k_w {
                            let ix = ix0 + (kx * p.dilation_w) as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            let ix = ix as usize;
                            let in_off = (iy * p.in_w + ix) * in_c;
                            let a = &input[in_off..in_off + in_c];
                            let tap = (ky * p.k_w + kx) * in_c;
                            let w = [
                                &weights[w_oc[0] + tap..w_oc[0] + tap + in_c],
                                &weights[w_oc[1] + tap..w_oc[1] + tap + in_c],
                                &weights[w_oc[2] + tap..w_oc[2] + tap + in_c],
                                &weights[w_oc[3] + tap..w_oc[3] + tap + in_c],
                            ];
                            dot_f32_1x4(a, w, &mut acc);
                        }
                    }
                    let out_base = (oy * p.out_w + ox) * out_c + oc;
                    for c in 0..4 {
                        output[out_base + c] = acc[c].clamp(act_min, act_max);
                    }
                    ox += 1;
                }
            }
        }
        oc += 4;
    }

    while oc < out_c {
        let w_oc = oc * filter_stride;
        let b_val = bias.map_or(0.0, |b| b[oc]);
        for oy in 0..p.out_h {
            let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
            for ox in 0..p.out_w {
                let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
                let mut acc = b_val;
                for ky in 0..p.k_h {
                    let iy = iy0 + (ky * p.dilation_h) as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    let iy = iy as usize;
                    for kx in 0..p.k_w {
                        let ix = ix0 + (kx * p.dilation_w) as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let ix = ix as usize;
                        let in_off = (iy * p.in_w + ix) * in_c;
                        let w_off = w_oc + (ky * p.k_w + kx) * in_c;
                        for ic in 0..in_c {
                            acc += input[in_off + ic] * weights[w_off + ic];
                        }
                    }
                }
                output[(oy * p.out_w + ox) * out_c + oc] = acc.clamp(act_min, act_max);
            }
        }
        oc += 1;
    }
}

/// F32 depthwise 2D convolution (`NHWC`, weights `[k_h, k_w, out_c]`).
pub fn depthwise_conv2d_f32(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    p: &DepthwiseConv2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    if p.depth_multiplier == 1 {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if p.in_c >= 4 {
                crate::neon::depthwise_conv2d_f32_dm1_neon(
                    input, weights, bias, p, act_min, act_max, output,
                );
                return;
            }
        }
        let c = p.in_c;
        for oy in 0..p.out_h {
            let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
            for ox in 0..p.out_w {
                let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
                let out_base = (oy * p.out_w + ox) * c;
                let mut ic = 0usize;
                while ic + 8 <= c {
                    let mut acc = [0.0f32; 8];
                    if let Some(b) = bias {
                        acc.copy_from_slice(&b[ic..ic + 8]);
                    }
                    for ky in 0..p.k_h {
                        let iy = iy0 + ky as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        let iy_off = (iy as usize) * p.in_w;
                        let w_ky_off = ky * p.k_w;
                        for kx in 0..p.k_w {
                            let ix = ix0 + kx as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            let in_s = &input[(iy_off + ix as usize) * c + ic..][..8];
                            let w_s = &weights[(w_ky_off + kx) * c + ic..][..8];
                            for k in 0..8 {
                                acc[k] = acc[k].algebraic_add(in_s[k].algebraic_mul(w_s[k]));
                            }
                        }
                    }
                    for k in 0..8 {
                        output[out_base + ic + k] = acc[k].clamp(act_min, act_max);
                    }
                    ic += 8;
                }
                while ic < c {
                    let mut acc = bias.map_or(0.0, |b| b[ic]);
                    for ky in 0..p.k_h {
                        let iy = iy0 + ky as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        for kx in 0..p.k_w {
                            let ix = ix0 + kx as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            acc += input[(iy as usize * p.in_w + ix as usize) * c + ic]
                                * weights[(ky * p.k_w + kx) * c + ic];
                        }
                    }
                    output[out_base + ic] = acc.clamp(act_min, act_max);
                    ic += 1;
                }
            }
        }
        return;
    }

    let out_c = p.in_c * p.depth_multiplier;
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * out_c;
            for ic in 0..p.in_c {
                for m in 0..p.depth_multiplier {
                    let oc = ic * p.depth_multiplier + m;
                    let mut acc = bias.map_or(0.0, |b| b[oc]);
                    for ky in 0..p.k_h {
                        let iy = iy0 + ky as isize;
                        if iy < 0 || iy >= p.in_h as isize {
                            continue;
                        }
                        for kx in 0..p.k_w {
                            let ix = ix0 + kx as isize;
                            if ix < 0 || ix >= p.in_w as isize {
                                continue;
                            }
                            acc += input[(iy as usize * p.in_w + ix as usize) * p.in_c + ic]
                                * weights[(ky * p.k_w + kx) * out_c + oc];
                        }
                    }
                    output[out_base + oc] = acc.clamp(act_min, act_max);
                }
            }
        }
    }
}

/// F32 fully connected layer (`weights [out_c, in_c]`).
#[inline]
pub fn fully_connected_f32(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    batches: usize,
    in_c: usize,
    out_c: usize,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    pointwise_conv2d_f32(
        input, weights, bias, batches, in_c, out_c, act_min, act_max, output,
    );
}

/// F32 2D max pooling (`NHWC`).
pub fn max_pool2d_f32(
    input: &[f32],
    p: &Pool2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.channels;
            for c in 0..p.channels {
                let mut best = f32::NEG_INFINITY;
                for ky in 0..p.k_h {
                    let iy = iy0 + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    for kx in 0..p.k_w {
                        let ix = ix0 + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        let v = input[(iy as usize * p.in_w + ix as usize) * p.channels + c];
                        if v > best {
                            best = v;
                        }
                    }
                }
                output[out_base + c] = best.clamp(act_min, act_max);
            }
        }
    }
}

/// F32 2D average pooling (`NHWC`).
pub fn avg_pool2d_f32(
    input: &[f32],
    p: &Pool2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.channels;
            for c in 0..p.channels {
                let mut sum = 0.0f32;
                let mut count = 0u32;
                for ky in 0..p.k_h {
                    let iy = iy0 + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    for kx in 0..p.k_w {
                        let ix = ix0 + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        sum += input[(iy as usize * p.in_w + ix as usize) * p.channels + c];
                        count += 1;
                    }
                }
                let avg = if count > 0 { sum / count as f32 } else { 0.0 };
                output[out_base + c] = avg.clamp(act_min, act_max);
            }
        }
    }
}

/// F32 element-wise add with broadcast support.
pub fn add_f32(a: &[f32], b: &[f32], act_min: f32, act_max: f32, output: &mut [f32]) {
    let b_len = b.len().max(1);
    for (i, (&va, dst)) in a.iter().zip(output.iter_mut()).enumerate() {
        *dst = (va + b[i % b_len]).clamp(act_min, act_max);
    }
}

/// F32 softmax over the last axis (`classes` stride).
pub fn softmax_f32(input: &[f32], classes: usize, output: &mut [f32]) {
    if classes == 0 {
        return;
    }
    let rows = input.len() / classes;
    for r in 0..rows {
        let src = &input[r * classes..(r + 1) * classes];
        let dst = &mut output[r * classes..(r + 1) * classes];
        let mut max_v = f32::NEG_INFINITY;
        for &v in src {
            if v > max_v {
                max_v = v;
            }
        }
        let mut sum = 0.0f32;
        for (&v, out) in src.iter().zip(dst.iter_mut()) {
            let e = exp_f32(v - max_v);
            *out = e;
            sum += e;
        }
        if sum > 0.0 {
            let inv = 1.0 / sum;
            for out in dst.iter_mut() {
                *out *= inv;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Bilinear resize (TFLite RESIZE_BILINEAR semantics)
// ---------------------------------------------------------------------------

/// NHWC geometry and flags of a bilinear resize (`[batches, in_h, in_w, channels]` to
/// `[batches, out_h, out_w, channels]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResizeBilinearParams {
    pub batches: usize,
    pub in_h: usize,
    pub in_w: usize,
    pub channels: usize,
    pub out_h: usize,
    pub out_w: usize,
    /// Map the corner pixels' centres onto each other (scale `(in - 1) / (out - 1)`).
    pub align_corners: bool,
    /// Sample at pixel centres (`(o + 0.5) * scale - 0.5`).
    pub half_pixel_centers: bool,
}

impl ResizeBilinearParams {
    #[inline]
    fn in_len(&self) -> usize {
        self.batches * self.in_h * self.in_w * self.channels
    }

    #[inline]
    fn out_len(&self) -> usize {
        self.batches * self.out_h * self.out_w * self.channels
    }
}

#[inline]
fn floor_i32(v: f32) -> i32 {
    let t = v as i32;
    if (t as f32) > v { t - 1 } else { t }
}

#[inline]
fn ceil_i32(v: f32) -> i32 {
    let t = v as i32;
    if (t as f32) < v { t + 1 } else { t }
}

/// Float source coordinate of output index `o` and its two neighbours, clamped to the input.
#[inline]
fn bilinear_coord_f32(o: usize, scale: f32, half_pixel: bool, size: usize) -> (f32, usize, usize) {
    let v = if half_pixel {
        (o as f32 + 0.5) * scale - 0.5
    } else {
        o as f32 * scale
    };
    let last = size.saturating_sub(1) as i32;
    let lo = floor_i32(v).max(0) as usize;
    let hi = ceil_i32(v).min(last).max(0) as usize;
    (v, lo, hi)
}

#[inline]
fn bilinear_scale_f32(in_size: usize, out_size: usize, align_corners: bool) -> f32 {
    if align_corners && out_size > 1 {
        in_size.saturating_sub(1) as f32 / (out_size - 1) as f32
    } else {
        in_size as f32 / out_size.max(1) as f32
    }
}

/// F32 bilinear resize. Each output is
/// `a (1 - dy)(1 - dx) + b dy (1 - dx) + c (1 - dy) dx + d dy dx` over the four neighbours,
/// with `dy = y - y0` against the clamped lower neighbour (TFLite's reference arithmetic,
/// in its order).
pub fn resize_bilinear_f32(input: &[f32], p: &ResizeBilinearParams, output: &mut [f32]) {
    if input.len() < p.in_len() || output.len() < p.out_len() {
        return;
    }
    let sy = bilinear_scale_f32(p.in_h, p.out_h, p.align_corners);
    let sx = bilinear_scale_f32(p.in_w, p.out_w, p.align_corners);
    let ch = p.channels;
    let mut o = 0usize;
    for b in 0..p.batches {
        let plane = b * p.in_h;
        for oy in 0..p.out_h {
            let (fy, y0, y1) = bilinear_coord_f32(oy, sy, p.half_pixel_centers, p.in_h);
            let dy = fy - y0 as f32;
            let row0 = (plane + y0) * p.in_w;
            let row1 = (plane + y1) * p.in_w;
            for ox in 0..p.out_w {
                let (fx, x0, x1) = bilinear_coord_f32(ox, sx, p.half_pixel_centers, p.in_w);
                let dx = fx - x0 as f32;
                let (i00, i10) = ((row0 + x0) * ch, (row1 + x0) * ch);
                let (i01, i11) = ((row0 + x1) * ch, (row1 + x1) * ch);
                for c in 0..ch {
                    output[o] = input[i00 + c] * (1.0 - dy) * (1.0 - dx)
                        + input[i10 + c] * dy * (1.0 - dx)
                        + input[i01 + c] * (1.0 - dy) * dx
                        + input[i11 + c] * dy * dx;
                    o += 1;
                }
            }
        }
    }
}

/// Fixed-point (10 fractional bits) scale of a resize axis, rounded to nearest.
#[inline]
fn bilinear_scale_q10(in_size: usize, out_size: usize, align_corners: bool) -> i64 {
    let (num, den) = if align_corners && out_size > 1 {
        (in_size.saturating_sub(1) as i64, (out_size - 1) as i64)
    } else {
        (in_size as i64, out_size.max(1) as i64)
    };
    ((1 << 10) * num + den / 2) / den
}

/// Fixed-point source coordinate (10 fractional bits) of output index `o` and its two
/// neighbours, clamped to the input. Divisions truncate toward zero, as in C.
#[inline]
fn bilinear_coord_q10(o: usize, scale: i64, half_pixel: bool, size: usize) -> (i64, usize, usize) {
    let v = if half_pixel {
        o as i64 * scale + scale / 2 - (1 << 9)
    } else {
        o as i64 * scale
    };
    let last = size.saturating_sub(1) as i64;
    let lo = (v / (1 << 10)).max(0) as usize;
    let hi = ((v + (1 << 10) - 1) / (1 << 10)).min(last).max(0) as usize;
    (v, lo, hi)
}

/// Integer-domain bilinear resize shared by the `i8` and `u8` kernels: weights in 10-bit
/// fixed point, the 20-bit sum rounded half away from zero (TFLite's reference
/// `ResizeBilinearInteger`, without single rounding). `get` reads element `i` of the input,
/// `put` writes element `i` of the output.
#[inline(always)]
fn resize_bilinear_int(
    p: &ResizeBilinearParams,
    get: impl Fn(usize) -> i64,
    mut put: impl FnMut(usize, i64),
) {
    const ONE: i64 = 1 << 10;
    let sy = bilinear_scale_q10(p.in_h, p.out_h, p.align_corners);
    let sx = bilinear_scale_q10(p.in_w, p.out_w, p.align_corners);
    let ch = p.channels;
    let mut o = 0usize;
    for b in 0..p.batches {
        let plane = b * p.in_h;
        for oy in 0..p.out_h {
            let (fy, y0, y1) = bilinear_coord_q10(oy, sy, p.half_pixel_centers, p.in_h);
            let wy = fy - ONE * y0 as i64;
            let row0 = (plane + y0) * p.in_w;
            let row1 = (plane + y1) * p.in_w;
            for ox in 0..p.out_w {
                let (fx, x0, x1) = bilinear_coord_q10(ox, sx, p.half_pixel_centers, p.in_w);
                let wx = fx - ONE * x0 as i64;
                let (w00, w10) = ((ONE - wy) * (ONE - wx), wy * (ONE - wx));
                let (w01, w11) = ((ONE - wy) * wx, wy * wx);
                let (i00, i10) = ((row0 + x0) * ch, (row1 + x0) * ch);
                let (i01, i11) = ((row0 + x1) * ch, (row1 + x1) * ch);
                for c in 0..ch {
                    let sum = get(i00 + c) * w00
                        + get(i10 + c) * w10
                        + get(i01 + c) * w01
                        + get(i11 + c) * w11;
                    let round = if sum > 0 { 1 << 19 } else { -(1 << 19) };
                    put(o, (sum + round) / (1 << 20));
                    o += 1;
                }
            }
        }
    }
}

/// INT8 bilinear resize in the integer domain, for input and output with the same
/// quantization (see `resize_bilinear_int`'s rounding).
pub fn resize_bilinear_i8(input: &[i8], p: &ResizeBilinearParams, output: &mut [i8]) {
    if input.len() < p.in_len() || output.len() < p.out_len() {
        return;
    }
    resize_bilinear_int(
        p,
        |i| i64::from(input[i]),
        |i, v| output[i] = v.clamp(-128, 127) as i8,
    );
}

/// UINT8 bilinear resize in the integer domain, for input and output with the same
/// quantization.
pub fn resize_bilinear_u8(input: &[u8], p: &ResizeBilinearParams, output: &mut [u8]) {
    if input.len() < p.in_len() || output.len() < p.out_len() {
        return;
    }
    resize_bilinear_int(
        p,
        |i| i64::from(input[i]),
        |i, v| output[i] = v.clamp(0, 255) as u8,
    );
}

/// [`resize_bilinear_i8`] on `i8` values stored as bytes (a tensor arena's view).
pub(crate) fn resize_bilinear_i8_bytes(input: &[u8], p: &ResizeBilinearParams, output: &mut [u8]) {
    if input.len() < p.in_len() || output.len() < p.out_len() {
        return;
    }
    resize_bilinear_int(
        p,
        |i| i64::from(input[i] as i8),
        |i, v| output[i] = v.clamp(-128, 127) as i8 as u8,
    );
}
