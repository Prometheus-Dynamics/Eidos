//! Float functions `core` lacks, for builds without `std`.
//!
//! [`Float`] gives `f32` / `f64` the std float methods Eidos calls, through
//! `libm`, under the same names. It comes into scope with
//! [`crate::prelude`] (`use eidos_core::prelude::*;`). Inherent methods win
//! over trait methods, so wherever `std` is linked the std methods run
//! exactly as before, and the trait only answers in a build without `std`.
//!
//! Exact either way (IEEE results that do not depend on the library):
//! `sqrt`, `floor`, `ceil`, `round`, `round_ties_even`, `trunc`, `fract`,
//! `mul_add` (a fused multiply-add), `rem_euclid`, and `powi` (the same
//! square-and-multiply sequence compiler-rt's `__powisf2` runs for std).
//! `abs`, `min`, `max`, `clamp`, `signum`, `copysign` and `recip` are `core`
//! methods and need nothing here.
//!
//! Transcendental functions (`exp`, `exp2`, `ln`, `ln_1p`, `log2`, `log10`,
//! `powf`, `cbrt`, `hypot`, `sin`, `cos`, `tan`, `sin_cos`, `asin`, `acos`,
//! `atan`, `atan2`, `tanh`) are libm's: they can differ from the platform's
//! libm in the last bit (within 1 ulp; see `tests::transcendental_agree`).

/// The std float methods Eidos uses, for builds without `std` (`libm`).
pub trait Float: Sized {
    fn sqrt(self) -> Self;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn round(self) -> Self;
    fn round_ties_even(self) -> Self;
    fn trunc(self) -> Self;
    fn fract(self) -> Self;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn rem_euclid(self, rhs: Self) -> Self;
    fn div_euclid(self, rhs: Self) -> Self;
    fn powi(self, n: i32) -> Self;
    fn powf(self, n: Self) -> Self;
    fn exp(self) -> Self;
    fn exp2(self) -> Self;
    fn ln(self) -> Self;
    fn ln_1p(self) -> Self;
    fn log2(self) -> Self;
    fn log10(self) -> Self;
    fn cbrt(self) -> Self;
    fn hypot(self, other: Self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn tan(self) -> Self;
    fn sin_cos(self) -> (Self, Self);
    fn asin(self) -> Self;
    fn acos(self) -> Self;
    fn atan(self) -> Self;
    fn atan2(self, other: Self) -> Self;
    fn tanh(self) -> Self;
}

macro_rules! float_impl {
    ($t:ty, $sqrt:ident, $floor:ident, $ceil:ident, $round:ident, $roundeven:ident,
     $trunc:ident, $fma:ident, $pow:ident, $exp:ident, $exp2:ident, $ln:ident, $ln1p:ident,
     $log2:ident, $log10:ident, $cbrt:ident, $hypot:ident, $sin:ident, $cos:ident, $tan:ident,
     $sincos:ident, $asin:ident, $acos:ident, $atan:ident, $atan2:ident, $tanh:ident) => {
        impl Float for $t {
            #[inline]
            fn sqrt(self) -> $t {
                libm::$sqrt(self)
            }
            #[inline]
            fn floor(self) -> $t {
                libm::$floor(self)
            }
            #[inline]
            fn ceil(self) -> $t {
                libm::$ceil(self)
            }
            #[inline]
            fn round(self) -> $t {
                libm::$round(self)
            }
            #[inline]
            fn round_ties_even(self) -> $t {
                libm::$roundeven(self)
            }
            #[inline]
            fn trunc(self) -> $t {
                libm::$trunc(self)
            }
            #[inline]
            fn fract(self) -> $t {
                // As std.
                self - libm::$trunc(self)
            }
            #[inline]
            fn mul_add(self, a: $t, b: $t) -> $t {
                libm::$fma(self, a, b)
            }
            #[inline]
            fn rem_euclid(self, rhs: $t) -> $t {
                // As std.
                let r = self % rhs;
                if r < 0.0 { r + rhs.abs() } else { r }
            }
            #[inline]
            fn div_euclid(self, rhs: $t) -> $t {
                // As std.
                let q = libm::$trunc(self / rhs);
                if self % rhs < 0.0 {
                    return if rhs > 0.0 { q - 1.0 } else { q + 1.0 };
                }
                q
            }
            #[inline]
            fn powi(self, n: i32) -> $t {
                // compiler-rt's `__powisf2` / `__powidf2`, which std's `powi`
                // lowers to, and the order LLVM expands a constant exponent in.
                let mut base = self;
                let mut r: $t = 1.0;
                let mut e = n;
                loop {
                    if e & 1 != 0 {
                        r *= base;
                    }
                    e /= 2;
                    if e == 0 {
                        break;
                    }
                    base *= base;
                }
                if n < 0 { 1.0 / r } else { r }
            }
            #[inline]
            fn powf(self, n: $t) -> $t {
                libm::$pow(self, n)
            }
            #[inline]
            fn exp(self) -> $t {
                libm::$exp(self)
            }
            #[inline]
            fn exp2(self) -> $t {
                libm::$exp2(self)
            }
            #[inline]
            fn ln(self) -> $t {
                libm::$ln(self)
            }
            #[inline]
            fn ln_1p(self) -> $t {
                libm::$ln1p(self)
            }
            #[inline]
            fn log2(self) -> $t {
                libm::$log2(self)
            }
            #[inline]
            fn log10(self) -> $t {
                libm::$log10(self)
            }
            #[inline]
            fn cbrt(self) -> $t {
                libm::$cbrt(self)
            }
            #[inline]
            fn hypot(self, other: $t) -> $t {
                libm::$hypot(self, other)
            }
            #[inline]
            fn sin(self) -> $t {
                libm::$sin(self)
            }
            #[inline]
            fn cos(self) -> $t {
                libm::$cos(self)
            }
            #[inline]
            fn tan(self) -> $t {
                libm::$tan(self)
            }
            #[inline]
            fn sin_cos(self) -> ($t, $t) {
                libm::$sincos(self)
            }
            #[inline]
            fn asin(self) -> $t {
                libm::$asin(self)
            }
            #[inline]
            fn acos(self) -> $t {
                libm::$acos(self)
            }
            #[inline]
            fn atan(self) -> $t {
                libm::$atan(self)
            }
            #[inline]
            fn atan2(self, other: $t) -> $t {
                libm::$atan2(self, other)
            }
            #[inline]
            fn tanh(self) -> $t {
                libm::$tanh(self)
            }
        }
    };
}

float_impl!(
    f32, sqrtf, floorf, ceilf, roundf, roundevenf, truncf, fmaf, powf, expf, exp2f, logf, log1pf,
    log2f, log10f, cbrtf, hypotf, sinf, cosf, tanf, sincosf, asinf, acosf, atanf, atan2f, tanhf
);
float_impl!(
    f64, sqrt, floor, ceil, round, roundeven, trunc, fma, pow, exp, exp2, log, log1p, log2, log10,
    cbrt, hypot, sin, cos, tan, sincos, asin, acos, atan, atan2, tanh
);

#[cfg(test)]
mod tests {
    //! The host tests link std, so the inherent std methods and these libm
    //! ones are compared directly (`Float::method(x)` names the trait's).
    use super::Float;

    fn samples_f32() -> impl Iterator<Item = f32> {
        let specials = [
            0.0f32,
            -0.0,
            0.5,
            -0.5,
            1.5,
            -1.5,
            2.5,
            -2.5,
            f32::MIN_POSITIVE,
            f32::MAX,
            f32::MIN,
            f32::EPSILON,
            f32::INFINITY,
            f32::NEG_INFINITY,
            8_388_607.5,
            -8_388_609.0,
        ];
        let sweep = (0..20_000u32).map(|i| {
            let t = i as f32 / 20_000.0;
            (t - 0.5) * 2_000.0 + t * t * 0.37
        });
        let bits = (0..4_000u32).map(|i| f32::from_bits(i.wrapping_mul(0x9E37_79B9) >> 1));
        specials.into_iter().chain(sweep).chain(bits)
    }

    fn same_f32(a: f32, b: f32) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    fn ulps_f32(a: f32, b: f32) -> u32 {
        if same_f32(a, b) {
            return 0;
        }
        if !a.is_finite() || !b.is_finite() {
            return u32::MAX;
        }
        let key = |x: f32| {
            let bits = x.to_bits() as i32;
            if bits < 0 { i32::MIN - bits } else { bits }
        };
        key(a).abs_diff(key(b))
    }

    #[test]
    fn exact_functions_match_std_bit_for_bit() {
        for x in samples_f32() {
            assert!(same_f32(Float::sqrt(x), x.sqrt()), "sqrt {x}");
            assert!(same_f32(Float::floor(x), x.floor()), "floor {x}");
            assert!(same_f32(Float::ceil(x), x.ceil()), "ceil {x}");
            assert!(same_f32(Float::round(x), x.round()), "round {x}");
            assert!(
                same_f32(Float::round_ties_even(x), x.round_ties_even()),
                "round_ties_even {x}"
            );
            assert!(same_f32(Float::trunc(x), x.trunc()), "trunc {x}");
            assert!(same_f32(Float::fract(x), x.fract()), "fract {x}");
            for y in [3.0f32, -3.0, 0.7, 255.0, 360.0] {
                assert!(
                    same_f32(Float::rem_euclid(x, y), x.rem_euclid(y)),
                    "rem_euclid {x} {y}"
                );
                assert!(
                    same_f32(Float::div_euclid(x, y), x.div_euclid(y)),
                    "div_euclid {x} {y}"
                );
                assert!(
                    same_f32(Float::mul_add(x, y, 0.25), x.mul_add(y, 0.25)),
                    "mul_add {x}"
                );
            }
            for n in [-3, -2, -1, 0, 1, 2, 3, 4, 7] {
                // std's powi goes through compiler-rt (or LLVM's expansion
                // of a constant exponent): the same multiplications.
                let n = core::hint::black_box(n);
                assert!(same_f32(Float::powi(x, n), x.powi(n)), "powi {x} {n}");
            }
            let xd = f64::from(x);
            assert_eq!(Float::sqrt(xd).to_bits(), xd.sqrt().to_bits());
            assert_eq!(Float::round(xd).to_bits(), xd.round().to_bits());
            assert_eq!(Float::floor(xd).to_bits(), xd.floor().to_bits());
            assert_eq!(
                Float::mul_add(xd, 1.5, -0.25).to_bits(),
                xd.mul_add(1.5, -0.25).to_bits()
            );
        }
    }

    /// libm's transcendental functions agree with the platform's within one
    /// unit in the last place on these samples (most are identical).
    #[test]
    fn transcendental_agree() {
        let mut worst = 0u32;
        for x in samples_f32().filter(|x| x.is_finite() && x.abs() < 1.0e4) {
            let pairs = [
                (Float::exp(x / 100.0), (x / 100.0).exp()),
                (Float::ln(x.abs() + 1.0), (x.abs() + 1.0).ln()),
                (Float::log2(x.abs() + 1.0), (x.abs() + 1.0).log2()),
                (Float::log10(x.abs() + 1.0), (x.abs() + 1.0).log10()),
                (Float::ln_1p(x.abs()), x.abs().ln_1p()),
                (Float::powf(x.abs(), 0.45), x.abs().powf(0.45)),
                (Float::cbrt(x), x.cbrt()),
                (Float::sin(x), x.sin()),
                (Float::cos(x), x.cos()),
                (Float::atan2(x, 3.0), x.atan2(3.0)),
                (Float::atan(x), x.atan()),
                (Float::asin(x / 1.0e4), (x / 1.0e4).asin()),
                (Float::acos(x / 1.0e4), (x / 1.0e4).acos()),
                (Float::hypot(x, 3.0), x.hypot(3.0)),
            ];
            for (ours, theirs) in pairs {
                let ulps = ulps_f32(ours, theirs);
                assert!(ulps <= 1, "{x}: {ours} vs {theirs}");
                worst = worst.max(ulps);
            }
        }
        assert!(worst <= 1);
    }
}
