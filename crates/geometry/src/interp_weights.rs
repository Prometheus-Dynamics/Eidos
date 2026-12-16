//! Separable tap weights for [`Interpolation::Cubic`] and
//! [`Interpolation::Lanczos3`], shared by resize, warps and remaps.
//!
//! Cubic is OpenCV's `interpolateCubic` (Keys kernel, `A = -0.75`) over taps
//! `floor(x) - 1 ..= floor(x) + 2`. Lanczos3 is the windowed sinc with
//! `a = 3` over the six taps `floor(x) - 2 ..= floor(x) + 3`, normalized to
//! sum to one the way OpenCV normalizes its `INTER_LANCZOS4` (`a = 4`,
//! eight taps) weights; OpenCV itself has no three-lobe Lanczos.
//!
//! [`Interpolation::Cubic`]: crate::Interpolation::Cubic
//! [`Interpolation::Lanczos3`]: crate::Interpolation::Lanczos3

#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The most taps a kernel reads per axis.
pub(crate) const MAX_TAPS: usize = 6;

/// Whether the build has a native vector backend. On the portable arrays
/// alone the per-pixel loops stay ahead for RGB and RGBA Lanczos3 (the
/// lane routes took 0.6-13% more x86 instructions there), so the warp and
/// resize lane routes leave those rows to them.
pub(crate) const NATIVE_LANES: bool = cfg!(any(
    all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(
        feature = "neon",
        any(target_arch = "aarch64", target_arch = "arm")
    ),
    all(feature = "rvv", target_arch = "riscv64"),
));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeparableKernel {
    Cubic,
    Lanczos3,
}

impl SeparableKernel {
    pub(crate) fn from_interpolation(interpolation: crate::Interpolation) -> Option<Self> {
        match interpolation {
            crate::Interpolation::Cubic => Some(Self::Cubic),
            crate::Interpolation::Lanczos3 => Some(Self::Lanczos3),
            _ => None,
        }
    }

    /// Taps per axis.
    pub(crate) const fn taps(self) -> usize {
        match self {
            Self::Cubic => 4,
            Self::Lanczos3 => 6,
        }
    }

    /// How many taps sit before `floor(x)`: the first tap is
    /// `floor(x) - lead()`.
    pub(crate) const fn lead(self) -> i32 {
        match self {
            Self::Cubic => 1,
            Self::Lanczos3 => 2,
        }
    }

    /// The weights of the [`taps`](Self::taps) taps for a fraction
    /// `fx` in `[0, 1)`; entries past `taps()` are zero.
    #[inline]
    pub(crate) fn weights(self, fx: f32) -> [f32; MAX_TAPS] {
        let mut out = [0.0f32; MAX_TAPS];
        match self {
            Self::Cubic => out[..4].copy_from_slice(&cubic_weights(fx)),
            Self::Lanczos3 => out = lanczos3_weights(fx),
        }
        out
    }
}

/// OpenCV's `interpolateCubic`, in `f32` and in its order of operations.
#[inline]
pub(crate) fn cubic_weights(x: f32) -> [f32; 4] {
    const A: f32 = -0.75;
    let w0 = ((A * (x + 1.0) - 5.0 * A) * (x + 1.0) + 8.0 * A) * (x + 1.0) - 4.0 * A;
    let w1 = ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0;
    let w2 = ((A + 2.0) * (1.0 - x) - (A + 3.0)) * (1.0 - x) * (1.0 - x) + 1.0;
    [w0, w1, w2, 1.0 - w0 - w1 - w2]
}

/// cos and sin of `pi k / 3` for `k = 2, 1, 0, -1, -2, -3`: tap `i` of
/// [`lanczos3_weights`] sits at distance `t = x + k` with `k = 2 - i`.
pub(crate) const LANCZOS3_COS_K: [f64; MAX_TAPS] = [-0.5, 0.5, 1.0, 0.5, -0.5, -1.0];
const ROOT3_2: f64 = 0.866_025_403_784_438_6;
pub(crate) const LANCZOS3_SIN_K: [f64; MAX_TAPS] = [ROOT3_2, ROOT3_2, 0.0, -ROOT3_2, -ROOT3_2, 0.0];

/// The `f64` inputs of [`lanczos3_weights`] at fraction `x`: `x` itself,
/// `sin(pi x)`, and `sin` and `cos` of `pi x / 3`.
#[inline]
pub(crate) fn lanczos3_sines(x: f32) -> [f64; 4] {
    use core::f64::consts::PI;
    let x = f64::from(x);
    let s1 = (PI * x).sin();
    let (s3, c3) = (PI * x / 3.0).sin_cos();
    [x, s1, s3, c3]
}

/// Whether a tap of [`lanczos3_weights`] at fraction `x` can sit within
/// `1e-9` of zero, where the weight is 1 instead of the quotient: a superset
/// test (taps sit at `x + 2 - i` for `x` in `[0, 1]`) that lane kernels use
/// to hand such fractions to the scalar weights.
#[inline]
pub(crate) fn lanczos3_near_tap(x: f64) -> bool {
    !(1e-8..=1.0 - 1e-8).contains(&x)
}

/// Normalized `sinc(t) * sinc(t / 3)` at the six tap distances
/// `t = x + 2 - i`, evaluated in `f64`.
///
/// `sin(pi t)` is `(-1)^k sin(pi x)` for `t = x + k`, and `sin(pi t / 3)`
/// follows from the angle-sum identity, so a point costs one `sin_cos` pair
/// per axis instead of twelve `sin` calls.
#[inline]
pub(crate) fn lanczos3_weights(x: f32) -> [f32; MAX_TAPS] {
    use core::f64::consts::PI;
    let [x, s1, s3, c3] = lanczos3_sines(x);
    let mut weights = [0.0f64; MAX_TAPS];
    let mut sum = 0.0f64;
    for (i, weight) in weights.iter_mut().enumerate() {
        let t = x + 2.0 - i as f64;
        *weight = if t.abs() < 1e-9 {
            1.0
        } else {
            // (-1)^k with k = 2 - i.
            let sin_pi_t = if i % 2 == 0 { s1 } else { -s1 };
            let sin_pi_t3 = s3 * LANCZOS3_COS_K[i] + c3 * LANCZOS3_SIN_K[i];
            3.0 * sin_pi_t * sin_pi_t3 / (PI * PI * t * t)
        };
        sum += *weight;
    }
    let mut out = [0.0f32; MAX_TAPS];
    for (out, weight) in out.iter_mut().zip(weights) {
        *out = (weight / sum) as f32;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{cubic_weights, lanczos3_weights};

    fn sinc(t: f64) -> f64 {
        if t == 0.0 {
            1.0
        } else {
            (core::f64::consts::PI * t).sin() / (core::f64::consts::PI * t)
        }
    }

    #[test]
    fn lanczos3_matches_the_direct_windowed_sinc() {
        for step in 0..64 {
            let x = step as f32 / 64.0;
            let direct = (0..6)
                .map(|i| {
                    let t = f64::from(x) + 2.0 - i as f64;
                    sinc(t) * sinc(t / 3.0)
                })
                .collect::<Vec<_>>();
            let sum: f64 = direct.iter().sum();
            let actual = lanczos3_weights(x);
            for (a, d) in actual.iter().zip(&direct) {
                assert!((f64::from(*a) - d / sum).abs() < 1e-6, "x={x}");
            }
        }
        assert_eq!(lanczos3_weights(0.0), [0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn cubic_weights_sum_to_one_and_interpolate_at_zero() {
        assert_eq!(cubic_weights(0.0), [0.0, 1.0, 0.0, 0.0]);
        for step in 0..32 {
            let w = cubic_weights(step as f32 / 32.0);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        }
        // OpenCV's half-way weights for A = -0.75.
        assert_eq!(cubic_weights(0.5), [-0.09375, 0.59375, 0.59375, -0.09375]);
    }
}
