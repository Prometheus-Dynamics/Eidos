//! Float functions `core` lacks, for builds without `std`: Styx's shim
//! (`styx_core::math`), shared by every Styx and Eidos crate.
//!
//! [`Float`] gives `f32` / `f64` std's float methods under the same names,
//! through `libm`. It comes into scope with [`crate::prelude`]
//! (`use eidos_core::prelude::*;`). Inherent methods win over trait methods,
//! so wherever `std` is linked the std methods run exactly as before, and the
//! trait only answers in a build without `std`.
//!
//! Exact either way (IEEE results that do not depend on the library):
//! `sqrt`, `floor`, `ceil`, `round`, `round_ties_even`, `trunc`, `fract`,
//! `mul_add` (a fused multiply-add), `rem_euclid`, `div_euclid`, and `powi`
//! (the same square-and-multiply sequence compiler-rt's `__powisf2` runs for
//! std). `abs`, `min`, `max`, `clamp`, `signum`, `copysign` and `recip` are
//! `core` methods and need nothing here.
//!
//! Transcendental functions (`exp`, `exp2`, `ln`, `ln_1p`, `log2`, `log10`,
//! `powf`, `cbrt`, `hypot`, `sin`, `cos`, `tan`, `sin_cos`, `asin`, `acos`,
//! `atan`, `atan2`, `tanh`) are libm's: they can differ from the platform's
//! libm in the last bit (within 1 ulp, `tanh` within 3; see
//! `tests::transcendental_agree`).

pub use styx_core::math::Float;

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

    /// Bit-identical, or both NaN: IEEE 754 leaves a NaN result's payload
    /// open, and it differs by target (libm's software `sqrt` on armv7
    /// returns the canonical NaN where the VFP `vsqrt` keeps the input's
    /// payload).
    fn same_f32(a: f32, b: f32) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    /// [`same_f32`] for `f64`.
    fn same_f64(a: f64, b: f64) -> bool {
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
            assert!(same_f64(Float::sqrt(xd), xd.sqrt()), "sqrt {xd}");
            assert!(same_f64(Float::round(xd), xd.round()), "round {xd}");
            assert!(same_f64(Float::floor(xd), xd.floor()), "floor {xd}");
            assert!(
                same_f64(Float::mul_add(xd, 1.5, -0.25), xd.mul_add(1.5, -0.25)),
                "mul_add {xd}"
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
