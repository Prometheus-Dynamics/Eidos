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
fn channel_mult(mults: &[FixedMultiplier], oc: usize) -> FixedMultiplier {
    if mults.len() == 1 {
        mults[0]
    } else {
        mults[oc]
    }
}

/// Zero-allocation INT8 1x1 pointwise convolution (`NHWC`, weights `[out_c, in_c]`).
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
    let act_min_i = i32::from(act_min);
    let act_max_i = i32::from(act_max);
    for p in 0..pixels {
        let in_row = &input[p * in_c..(p + 1) * in_c];
        let out_row = &mut output[p * out_c..(p + 1) * out_c];
        for oc in 0..out_c {
            let w_row = &weights[oc * in_c..(oc + 1) * in_c];
            let mut acc = bias.map_or(0, |b| b[oc]);
            acc += dot_i8_offset(in_row, w_row, in_zp, weight_zp);
            let scaled = multiply_by_quantized_multiplier(acc, channel_mult(multipliers, oc));
            out_row[oc] = (scaled + out_zp).clamp(act_min_i, act_max_i) as i8;
        }
    }
}

/// Zero-allocation INT8 2D convolution (`NHWC`, weights `[out_c, k_h, k_w, in_c]`).
/// Automatically dispatches `1x1` stride-1 unpadded convolutions to [`pointwise_conv2d_i8`].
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

    for oy in 0..p.out_h {
        let iy_origin = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix_origin = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.out_c;
            for oc in 0..p.out_c {
                let mut acc = bias.map_or(0, |b| b[oc]);
                let w_oc = oc * filter_stride;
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
                        let in_off = (iy * p.in_w + ix) * p.in_c;
                        let w_off = w_oc + (ky * p.k_w + kx) * p.in_c;
                        acc += dot_i8_offset(
                            &input[in_off..in_off + p.in_c],
                            &weights[w_off..w_off + p.in_c],
                            p.in_zp,
                            p.weight_zp,
                        );
                    }
                }
                let scaled = multiply_by_quantized_multiplier(acc, channel_mult(multipliers, oc));
                output[out_base + oc] = (scaled + p.out_zp).clamp(act_min, act_max) as i8;
            }
        }
    }
}

/// Zero-allocation INT8 depthwise 2D convolution (`NHWC`, weights `[k_h, k_w, out_c]`).
pub fn depthwise_conv2d_i8(
    input: &[i8],
    weights: &[i8],
    bias: Option<&[i32]>,
    multipliers: &[FixedMultiplier],
    p: &DepthwiseConv2dParams,
    output: &mut [i8],
) {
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

/// Zero-allocation INT8 2D average pooling (`NHWC`).
pub fn avg_pool2d_i8(input: &[i8], p: &Pool2dParams, output: &mut [i8]) {
    let act_min = i32::from(p.act_min);
    let act_max = i32::from(p.act_max);
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.channels;
            for c in 0..p.channels {
                let mut sum = 0i32;
                let mut count = 0i32;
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
                        sum +=
                            i32::from(input[(iy as usize * p.in_w + ix as usize) * p.channels + c]);
                        count += 1;
                    }
                }
                let avg = if count > 0 {
                    if sum >= 0 {
                        (sum + count / 2) / count
                    } else {
                        (sum - count / 2) / count
                    }
                } else {
                    0
                };
                output[out_base + c] = avg.clamp(act_min, act_max) as i8;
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

/// F32 2D convolution (`NHWC`, weights `[out_c, k_h, k_w, in_c]`).
pub fn conv2d_f32(
    input: &[f32],
    weights: &[f32],
    bias: Option<&[f32]>,
    p: &Conv2dParams,
    act_min: f32,
    act_max: f32,
    output: &mut [f32],
) {
    let filter_stride = p.k_h * p.k_w * p.in_c;
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            let out_base = (oy * p.out_w + ox) * p.out_c;
            for oc in 0..p.out_c {
                let mut acc = bias.map_or(0.0, |b| b[oc]);
                let w_oc = oc * filter_stride;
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
                        let in_off = (iy * p.in_w + ix) * p.in_c;
                        let w_off = w_oc + (ky * p.k_w + kx) * p.in_c;
                        for ic in 0..p.in_c {
                            acc += input[in_off + ic] * weights[w_off + ic];
                        }
                    }
                }
                output[out_base + oc] = acc.clamp(act_min, act_max);
            }
        }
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
    for b in 0..batches {
        let in_row = &input[b * in_c..(b + 1) * in_c];
        let out_row = &mut output[b * out_c..(b + 1) * out_c];
        for oc in 0..out_c {
            let w_row = &weights[oc * in_c..(oc + 1) * in_c];
            let mut acc = bias.map_or(0.0, |bi| bi[oc]);
            for ic in 0..in_c {
                acc += in_row[ic] * w_row[ic];
            }
            out_row[oc] = acc.clamp(act_min, act_max);
        }
    }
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
