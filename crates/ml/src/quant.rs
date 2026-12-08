//! Pure `#![no_std]` fixed-point INT8 quantization math and `f32`-only
//! elementary approximations (zero `f64`, zero heap allocations).

/// Affine quantization parameters (`real = scale * (q - zero_point)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuantParams {
    pub scale: f32,
    pub zero_point: i32,
}

impl Default for QuantParams {
    fn default() -> Self {
        Self {
            scale: 1.0,
            zero_point: 0,
        }
    }
}

impl QuantParams {
    #[inline]
    pub const fn new(scale: f32, zero_point: i32) -> Self {
        Self { scale, zero_point }
    }

    #[inline]
    pub fn dequantize_i8(self, q: i8) -> f32 {
        (i32::from(q) - self.zero_point) as f32 * self.scale
    }

    #[inline]
    pub fn quantize_i8(self, v: f32) -> i8 {
        if self.scale <= 0.0 || !v.is_finite() {
            return self.zero_point.clamp(-128, 127) as i8;
        }
        let scaled = v / self.scale;
        let rounded = if scaled >= 0.0 {
            (scaled + 0.5) as i32
        } else {
            (scaled - 0.5) as i32
        };
        (rounded + self.zero_point).clamp(-128, 127) as i8
    }

    #[inline]
    pub fn dequantize_u8(self, q: u8) -> f32 {
        (i32::from(q) - self.zero_point) as f32 * self.scale
    }

    #[inline]
    pub fn quantize_u8(self, v: f32) -> u8 {
        if self.scale <= 0.0 || !v.is_finite() {
            return self.zero_point.clamp(0, 255) as u8;
        }
        let scaled = v / self.scale;
        let rounded = if scaled >= 0.0 {
            (scaled + 0.5) as i32
        } else {
            (scaled - 0.5) as i32
        };
        (rounded + self.zero_point).clamp(0, 255) as u8
    }

    /// Converts a `U8` tensor's affine quantization (`zp in 0..=255`) into the
    /// exact algebraically equivalent signed `I8` quantization (`q_s = q_u ^ 0x80`,
    /// `zp_s = zp_u - 128`).
    #[inline]
    pub const fn u8_as_shifted_i8(self) -> Self {
        Self {
            scale: self.scale,
            zero_point: self.zero_point - 128,
        }
    }
}

/// Fixed-point requantization multiplier (`multiplier * 2^shift`, with
/// `multiplier` in `[2^30, 2^31 - 1]` representing `[0.5, 1.0)`).
///
/// Matches TFLite / gemmlowp `MultiplyByQuantizedMultiplier` so INT8 kernels
/// perform zero floating-point operations in their hot loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedMultiplier {
    pub multiplier: i32,
    pub shift: i8,
}

impl Default for FixedMultiplier {
    fn default() -> Self {
        Self {
            multiplier: 1 << 30,
            shift: 1,
        }
    }
}

/// Decomposes a positive `f32` multiplier `m` into `(multiplier, shift)` such
/// that `m ≈ (multiplier / 2^31) * 2^shift`, using pure IEEE-754 bit operations
/// (no `f64`, no `libm`).
pub fn quantize_multiplier(real_multiplier: f32) -> FixedMultiplier {
    if !real_multiplier.is_finite() || real_multiplier <= 0.0 {
        return FixedMultiplier {
            multiplier: 0,
            shift: 0,
        };
    }
    let bits = real_multiplier.to_bits();
    let exp_raw = ((bits >> 23) & 0xFF) as i32;
    let frac = bits & 0x007F_FFFF;

    // Extract normalized significand in [0.5, 1.0) and binary exponent.
    let (mut sig_q31, shift) = if exp_raw == 0 {
        // Subnormal f32: normalize leading 1 into bit 30.
        if frac == 0 {
            return FixedMultiplier {
                multiplier: 0,
                shift: 0,
            };
        }
        let lz = frac.leading_zeros() as i32; // in 9..=31
        let shift_to_30 = lz - 1;
        let sig = (frac << shift_to_30) as i64;
        // Original value = frac * 2^-149 = (sig / 2^31) * 2^(31 - shift_to_30 - 149)
        (sig, 31 - shift_to_30 - 149)
    } else {
        // Normal f32: value = (1 + frac / 2^23) * 2^(exp_raw - 127)
        //                   = ((2^23 + frac) / 2^24) * 2^(exp_raw - 126)
        //                   = (((2^23 + frac) << 7) / 2^31) * 2^(exp_raw - 126)
        let sig = ((0x0080_0000u32 | frac) as i64) << 7; // in [2^30, 2^31 - 128]
        (sig, exp_raw - 126)
    };

    if sig_q31 >= (1i64 << 31) {
        sig_q31 >>= 1;
        return FixedMultiplier {
            multiplier: sig_q31 as i32,
            shift: (shift + 1).clamp(-31, 30) as i8,
        };
    }
    FixedMultiplier {
        multiplier: sig_q31 as i32,
        shift: shift.clamp(-31, 30) as i8,
    }
}

/// Computes `FixedMultiplier` for `effective_scale = (in_scale * weight_scale) / out_scale`.
#[inline]
pub fn requantize_multiplier(in_scale: f32, weight_scale: f32, out_scale: f32) -> FixedMultiplier {
    if out_scale <= 0.0 || !out_scale.is_finite() {
        return FixedMultiplier {
            multiplier: 0,
            shift: 0,
        };
    }
    quantize_multiplier((in_scale * weight_scale) / out_scale)
}

/// Exact integer saturating rounding doubling high multiply + rounding divide by
/// power of two (TFLite / gemmlowp semantics, pure `i64`/`i32` math).
#[inline(always)]
pub fn multiply_by_quantized_multiplier(x: i32, mult: FixedMultiplier) -> i32 {
    if mult.multiplier == 0 || x == 0 {
        return 0;
    }
    let left_shift = if mult.shift > 0 { mult.shift as u32 } else { 0 };
    let right_shift = if mult.shift < 0 {
        (-mult.shift) as u32
    } else {
        0
    };

    // Saturating left shift before high multiply.
    let x_shifted = if left_shift > 0 {
        (i64::from(x) << left_shift).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    } else {
        x
    };

    // SaturatingRoundingDoublingHighMul(x_shifted, mult.multiplier)
    let ab = i64::from(x_shifted) * i64::from(mult.multiplier);
    let nudge: i64 = if ab >= 0 { 1 << 30 } else { 1 - (1 << 30) };
    let high = ((ab + nudge) / (1i64 << 31)).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;

    if right_shift == 0 {
        return high;
    }
    if right_shift >= 31 {
        return 0;
    }
    // RoundingDivideByPOT(high, right_shift)
    let mask = (1i32 << right_shift) - 1;
    let remainder = high & mask;
    let threshold = (mask >> 1) + i32::from(high < 0);
    (high >> right_shift) + i32::from(remainder > threshold)
}

/// Pure `#![no_std]` `f32` `exp(x)` approximation accurate to `< 1e-5` relative
/// error across `[-80.0, 80.0]` using Cody-Waite range reduction and a degree-5
/// minimax polynomial (zero `f64`, zero `libm`).
#[inline]
pub fn exp_f32(x: f32) -> f32 {
    if !x.is_finite() {
        return if x.is_sign_positive() {
            f32::INFINITY
        } else {
            0.0
        };
    }
    let x = x.clamp(-87.0, 88.0);
    const INV_LN2: f32 = core::f32::consts::LOG2_E;
    const LN2_HI: f32 = 0.693_145_75;
    const LN2_LO: f32 = 1.428_606_8e-6;

    let kf = x * INV_LN2;
    let k = if kf >= 0.0 {
        (kf + 0.5) as i32
    } else {
        (kf - 0.5) as i32
    };
    let r = (x - (k as f32) * LN2_HI) - (k as f32) * LN2_LO;

    // Degree-5 Taylor/minimax polynomial for exp(r) on [-ln2/2, ln2/2].
    let p =
        1.0 + r * (1.0 + r * (0.5 + r * (0.166_666_67 + r * (0.041_666_668 + r * 0.008_333_334))));

    let exp_bits = ((k + 127).clamp(1, 254) as u32) << 23;
    p * f32::from_bits(exp_bits)
}

/// Pure `#![no_std]` `f32` logistic sigmoid `1 / (1 + exp(-x))` (zero `f64`).
#[inline]
pub fn sigmoid_f32(x: f32) -> f32 {
    if x >= 0.0 {
        let e = exp_f32(-x);
        1.0 / (1.0 + e)
    } else {
        let e = exp_f32(x);
        e / (1.0 + e)
    }
}

/// Pure `#![no_std]` `f32` SiLU / Swish activation `x * sigmoid(x)`.
#[inline]
pub fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_multiplier_matches_float_reference() {
        for &(scale, x) in &[
            (0.003_906_25_f32, 1024i32),
            (0.125_f32, -320i32),
            (0.75_f32, 500i32),
            (2.5_f32, 100i32),
            (0.000_25_f32, 100_000i32),
        ] {
            let mult = quantize_multiplier(scale);
            let got = multiply_by_quantized_multiplier(x, mult);
            let expected = (x as f32 * scale).round() as i32;
            assert!(
                (got - expected).abs() <= 1,
                "scale={scale} x={x}: got={got}, expected={expected}, mult={mult:?}"
            );
        }
    }

    #[test]
    fn exp_and_sigmoid_are_accurate() {
        for &x in &[-10.0_f32, -2.5, -0.5, 0.0, 0.5, 2.5, 10.0] {
            let got = exp_f32(x);
            let ref_v = x.exp();
            let rel = (got - ref_v).abs() / ref_v.max(1e-12);
            assert!(rel < 1e-4, "exp({x}): got={got}, ref={ref_v}, rel={rel}");
        }
        assert!((sigmoid_f32(0.0) - 0.5).abs() < 1e-6);
        assert!(sigmoid_f32(10.0) > 0.9999);
        assert!(sigmoid_f32(-10.0) < 0.0001);
    }
}
