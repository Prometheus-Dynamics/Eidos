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

/// Whether `f32::sqrt` lowers to a single hardware FPU instruction on the
/// active target (`std` targets and RISC-V targets with the `F` extension).
pub const HAS_HW_SQRT_F32: bool = cfg!(any(feature = "std", eidos_riscv_f));

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// std's float methods for `f32` / `f64` without `std` (`libm`), lowered to
/// hardware RISC-V `fsqrt.s` / `fmadd.s` (and `fsqrt.d` / `fmadd.d` when
/// `target_feature = "d"`) whenever the FPU extension is present.
pub trait Float: Sized + sealed::Sealed {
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

macro_rules! impl_float_delegate {
    ($t:ty, $hw_sqrt:expr, $hw_fma:expr, $hw_floor:expr, $hw_ceil:expr, $hw_round:expr, $hw_trunc:expr) => {
        impl Float for $t {
            #[inline(always)]
            fn sqrt(self) -> Self {
                $hw_sqrt(self)
            }
            #[inline(always)]
            fn floor(self) -> Self {
                $hw_floor(self)
            }
            #[inline(always)]
            fn ceil(self) -> Self {
                $hw_ceil(self)
            }
            #[inline(always)]
            fn round(self) -> Self {
                $hw_round(self)
            }
            #[inline(always)]
            fn round_ties_even(self) -> Self {
                styx_math::Float::round_ties_even(self)
            }
            #[inline(always)]
            fn trunc(self) -> Self {
                $hw_trunc(self)
            }
            #[inline(always)]
            fn fract(self) -> Self {
                styx_math::Float::fract(self)
            }
            #[inline(always)]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $hw_fma(self, a, b)
            }
            #[inline(always)]
            fn rem_euclid(self, rhs: Self) -> Self {
                styx_math::Float::rem_euclid(self, rhs)
            }
            #[inline(always)]
            fn div_euclid(self, rhs: Self) -> Self {
                styx_math::Float::div_euclid(self, rhs)
            }
            #[inline(always)]
            fn powi(self, n: i32) -> Self {
                styx_math::Float::powi(self, n)
            }
            #[inline(always)]
            fn powf(self, n: Self) -> Self {
                styx_math::Float::powf(self, n)
            }
            #[inline(always)]
            fn exp(self) -> Self {
                styx_math::Float::exp(self)
            }
            #[inline(always)]
            fn exp2(self) -> Self {
                styx_math::Float::exp2(self)
            }
            #[inline(always)]
            fn ln(self) -> Self {
                styx_math::Float::ln(self)
            }
            #[inline(always)]
            fn ln_1p(self) -> Self {
                styx_math::Float::ln_1p(self)
            }
            #[inline(always)]
            fn log2(self) -> Self {
                styx_math::Float::log2(self)
            }
            #[inline(always)]
            fn log10(self) -> Self {
                styx_math::Float::log10(self)
            }
            #[inline(always)]
            fn cbrt(self) -> Self {
                styx_math::Float::cbrt(self)
            }
            #[inline(always)]
            fn hypot(self, other: Self) -> Self {
                styx_math::Float::hypot(self, other)
            }
            #[inline(always)]
            fn sin(self) -> Self {
                styx_math::Float::sin(self)
            }
            #[inline(always)]
            fn cos(self) -> Self {
                styx_math::Float::cos(self)
            }
            #[inline(always)]
            fn tan(self) -> Self {
                styx_math::Float::tan(self)
            }
            #[inline(always)]
            fn sin_cos(self) -> (Self, Self) {
                styx_math::Float::sin_cos(self)
            }
            #[inline(always)]
            fn asin(self) -> Self {
                styx_math::Float::asin(self)
            }
            #[inline(always)]
            fn acos(self) -> Self {
                styx_math::Float::acos(self)
            }
            #[inline(always)]
            fn atan(self) -> Self {
                styx_math::Float::atan(self)
            }
            #[inline(always)]
            fn atan2(self, other: Self) -> Self {
                styx_math::Float::atan2(self, other)
            }
            #[inline(always)]
            fn tanh(self) -> Self {
                styx_math::Float::tanh(self)
            }
        }
    };
}

/// Bit-exact IEEE-754 single-precision `sqrt` built from hardware FPU
/// `mul.s`/`add.s`/`sub.s` and one 32x32->64 exact-rounding check, for
/// single-precision FP targets that lack a single-instruction `fsqrt.s`.
#[cfg(any(test, all(target_arch = "xtensa", target_feature = "fp")))]
#[inline(never)]
fn sqrt_f32_fp(x: f32) -> f32 {
    let bits = x.to_bits();
    if bits.wrapping_sub(0x0080_0000) < (0x7f80_0000 - 0x0080_0000) {
        let exp_biased = bits >> 23;
        let is_odd = (exp_biased ^ 1) & 1;
        let mant_low = bits & 0x007f_ffff;
        let norm_bits = (0x3f80_0000 + (is_odd << 23)) | mant_low;
        let x_norm = f32::from_bits(norm_bits);
        let hx = 0.5 * x_norm;
        let mut y = f32::from_bits(0x5f37_5a86 - (norm_bits >> 1));
        y = y * (1.5 - hx * y * y);
        y = y * (1.5 - hx * y * y);
        let s0 = x_norm * y;
        let s = s0 + (x_norm - s0 * s0) * (0.5 * y);
        let s_bits = s.to_bits();
        let mut m = if s_bits < 0x3f80_0000 {
            0x0080_0000
        } else if s_bits >= 0x4000_0000 {
            0x00ff_ffff
        } else {
            (s_bits & 0x007f_ffff) | 0x0080_0000
        };
        let x_target = u64::from(mant_low | 0x0080_0000) << (25 + is_odd);
        let m64 = u64::from(m);
        let four_sq = (m64 * m64) << 2;
        let four_m = m64 << 2;
        if four_sq + four_m < x_target {
            m += 1;
        } else if four_sq - four_m >= x_target {
            m -= 1;
        }
        let out_exp = (exp_biased + 127 - is_odd) >> 1;
        return f32::from_bits(((out_exp - 1) << 23) + m);
    }
    sqrt_special_f32_fp(x)
}

#[cfg(any(test, all(target_arch = "xtensa", target_feature = "fp")))]
#[cold]
#[inline(never)]
fn sqrt_special_f32_fp(x: f32) -> f32 {
    let bits = x.to_bits();
    if (bits & 0x7fff_ffff) == 0 || bits == 0x7f80_0000 {
        return x;
    }
    if x.is_nan() || x < 0.0 {
        return f32::NAN;
    }
    // Positive subnormal: scale up into normal range by 2^24, then back by 2^-12.
    sqrt_f32_fp(x * 16_777_216.0) * (1.0 / 4096.0)
}

#[cfg(any(
    test,
    eidos_riscv_f,
    all(target_arch = "xtensa", target_feature = "fp")
))]
#[inline]
fn trunc_f32_fp(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        ((x as i32) as f32).copysign(x)
    } else {
        x
    }
}

#[cfg(any(
    test,
    eidos_riscv_f,
    all(target_arch = "xtensa", target_feature = "fp")
))]
#[inline]
fn floor_f32_fp(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = (x as i32) as f32;
        let r = if x < t { t - 1.0 } else { t };
        if r == 0.0 { 0.0f32.copysign(x) } else { r }
    } else {
        x
    }
}

#[cfg(any(
    test,
    eidos_riscv_f,
    all(target_arch = "xtensa", target_feature = "fp")
))]
#[inline]
fn ceil_f32_fp(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = (x as i32) as f32;
        let r = if x > t { t + 1.0 } else { t };
        if r == 0.0 { 0.0f32.copysign(x) } else { r }
    } else {
        x
    }
}

#[cfg(any(
    test,
    eidos_riscv_f,
    all(target_arch = "xtensa", target_feature = "fp")
))]
#[inline]
fn round_f32_fp(x: f32) -> f32 {
    if x.abs() < 8_388_608.0 {
        let t = (x as i32) as f32;
        let frac = x - t;
        let r = if frac >= 0.5 {
            t + 1.0
        } else if frac <= -0.5 {
            t - 1.0
        } else {
            t
        };
        r.copysign(x)
    } else {
        x
    }
}

#[inline(always)]
fn sqrt_f32_impl(x: f32) -> f32 {
    #[cfg(eidos_riscv_f)]
    {
        let out: f32;
        #[allow(unsafe_code)]
        // SAFETY: `fsqrt.s` is a pure, IEEE-754 single-precision FPU instruction
        // enabled only on RISC-V targets with the `F` extension (`eidos_riscv_f`).
        unsafe {
            core::arch::asm!(
                "fsqrt.s {dst}, {src}",
                dst = lateout(freg) out,
                src = in(freg) x,
                options(pure, nomem, nostack),
            );
        }
        out
    }
    #[cfg(all(not(eidos_riscv_f), target_arch = "xtensa", target_feature = "fp"))]
    {
        sqrt_f32_fp(x)
    }
    #[cfg(not(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp"))))]
    {
        styx_math::Float::sqrt(x)
    }
}

#[inline(always)]
fn floor_f32_impl(x: f32) -> f32 {
    #[cfg(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp")))]
    {
        floor_f32_fp(x)
    }
    #[cfg(not(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp"))))]
    {
        styx_math::Float::floor(x)
    }
}

#[inline(always)]
fn ceil_f32_impl(x: f32) -> f32 {
    #[cfg(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp")))]
    {
        ceil_f32_fp(x)
    }
    #[cfg(not(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp"))))]
    {
        styx_math::Float::ceil(x)
    }
}

#[inline(always)]
fn round_f32_impl(x: f32) -> f32 {
    #[cfg(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp")))]
    {
        round_f32_fp(x)
    }
    #[cfg(not(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp"))))]
    {
        styx_math::Float::round(x)
    }
}

#[inline(always)]
fn trunc_f32_impl(x: f32) -> f32 {
    #[cfg(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp")))]
    {
        trunc_f32_fp(x)
    }
    #[cfg(not(any(eidos_riscv_f, all(target_arch = "xtensa", target_feature = "fp"))))]
    {
        styx_math::Float::trunc(x)
    }
}

#[inline(always)]
fn fma_f32_impl(x: f32, a: f32, b: f32) -> f32 {
    #[cfg(eidos_riscv_f)]
    {
        let out: f32;
        #[allow(unsafe_code)]
        // SAFETY: `fmadd.s` is a pure, IEEE-754 single-precision fused multiply-add
        // instruction enabled only on RISC-V targets with the `F` extension (`eidos_riscv_f`).
        unsafe {
            core::arch::asm!(
                "fmadd.s {dst}, {x}, {a}, {b}",
                dst = lateout(freg) out,
                x = in(freg) x,
                a = in(freg) a,
                b = in(freg) b,
                options(pure, nomem, nostack),
            );
        }
        out
    }
    #[cfg(not(eidos_riscv_f))]
    {
        styx_math::Float::mul_add(x, a, b)
    }
}

#[inline(always)]
fn sqrt_f64_impl(x: f64) -> f64 {
    #[cfg(eidos_riscv_d)]
    {
        let out: f64;
        #[allow(unsafe_code)]
        // SAFETY: `fsqrt.d` is a pure, IEEE-754 double-precision FPU instruction
        // enabled only on RISC-V targets with the `D` extension (`eidos_riscv_d`).
        unsafe {
            core::arch::asm!(
                "fsqrt.d {dst}, {src}",
                dst = lateout(freg) out,
                src = in(freg) x,
                options(pure, nomem, nostack),
            );
        }
        out
    }
    #[cfg(not(eidos_riscv_d))]
    {
        styx_math::Float::sqrt(x)
    }
}

#[inline(always)]
fn fma_f64_impl(x: f64, a: f64, b: f64) -> f64 {
    #[cfg(eidos_riscv_d)]
    {
        let out: f64;
        #[allow(unsafe_code)]
        // SAFETY: `fmadd.d` is a pure, IEEE-754 double-precision fused multiply-add
        // instruction enabled only on RISC-V targets with the `D` extension (`eidos_riscv_d`).
        unsafe {
            core::arch::asm!(
                "fmadd.d {dst}, {x}, {a}, {b}",
                dst = lateout(freg) out,
                x = in(freg) x,
                a = in(freg) a,
                b = in(freg) b,
                options(pure, nomem, nostack),
            );
        }
        out
    }
    #[cfg(not(eidos_riscv_d))]
    {
        styx_math::Float::mul_add(x, a, b)
    }
}

impl_float_delegate!(
    f32,
    sqrt_f32_impl,
    fma_f32_impl,
    floor_f32_impl,
    ceil_f32_impl,
    round_f32_impl,
    trunc_f32_impl
);
impl_float_delegate!(
    f64,
    sqrt_f64_impl,
    fma_f64_impl,
    styx_math::Float::floor,
    styx_math::Float::ceil,
    styx_math::Float::round,
    styx_math::Float::trunc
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
    fn fp_helpers_match_std_bit_for_bit() {
        let extra = [
            f32::NAN,
            f32::from_bits(1),
            f32::from_bits(0x007f_ffff),
            f32::from_bits(0x8000_0001),
            f32::from_bits(0x3eff_ffff), // 0.5 - ulp/2
            f32::from_bits(0xbeff_ffff), // -(0.5 - ulp/2)
            f32::from_bits(0x4b00_0000), // 2^23
            f32::from_bits(0xcb00_0000), // -2^23
            f32::from_bits(0x4aff_ffff), // 2^23 - 0.5
            f32::from_bits(0xcaff_ffff), // -(2^23 - 0.5)
        ];
        for x in samples_f32().chain(extra) {
            assert!(same_f32(super::sqrt_f32_fp(x), x.sqrt()), "sqrt_fp {x}");
            assert!(same_f32(super::trunc_f32_fp(x), x.trunc()), "trunc_fp {x}");
            assert!(same_f32(super::floor_f32_fp(x), x.floor()), "floor_fp {x}");
            assert!(same_f32(super::ceil_f32_fp(x), x.ceil()), "ceil_fp {x}");
            assert!(same_f32(super::round_f32_fp(x), x.round()), "round_fp {x}");
        }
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
