//! Which kernel family a call runs: scalar, or one of the opt-in vector
//! backends. Every vector kernel computes exactly what its scalar kernel
//! does (integer logic, or IEEE float operations in the same order with no
//! fused multiply-add), so a route changes speed only.
//!
//! An explicitly enabled architecture backend keeps priority on its target
//! (`neon` on AArch64, `x86` on x86, `rvv` on riscv64, whose kernels fall
//! back to scalar per call when the core has no V); `simd` (portable vectors through
//! `wide`) is the fallback for builds that enable it without one.

use eidos_core::CvBackendKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    // Constructed by builds without a vector backend and by the tests.
    #[allow(dead_code)]
    Scalar,
    // Outranked by an architecture backend where one is enabled.
    #[cfg(feature = "simd")]
    #[allow(dead_code)]
    Simd,
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    X86,
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    Neon,
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    Rvv,
    /// 32-bit ARM NEON (inline assembly; NEON detected at run time, each
    /// kernel falling back to scalar per call without it). Ops with no
    /// ARMv7 kernel run their scalar code on this route.
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    Armv7,
}

impl Route {
    /// The route this build prefers.
    pub(crate) fn best() -> Self {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            Self::Neon
        }
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        {
            Self::X86
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        {
            Self::Rvv
        }
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        {
            Self::Armv7
        }
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))),
            not(all(feature = "rvv", target_arch = "riscv64")),
            not(all(feature = "neon", target_arch = "arm", target_os = "linux")),
            feature = "simd"
        ))]
        {
            Self::Simd
        }
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "rvv", target_arch = "riscv64"),
            all(feature = "neon", target_arch = "arm", target_os = "linux"),
            feature = "simd"
        )))]
        {
            Self::Scalar
        }
    }

    /// The route an op with no ARMv7 kernel runs on the ARMv7 route: the
    /// portable kernels where `simd` is on, else scalar.
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    pub(crate) fn armv7_fallback() -> Self {
        #[cfg(feature = "simd")]
        {
            Self::Simd
        }
        #[cfg(not(feature = "simd"))]
        {
            Self::Scalar
        }
    }

    /// Every route this build has, scalar first (the backend tests run each).
    #[cfg(test)]
    pub(crate) fn all() -> alloc::vec::Vec<Self> {
        #[allow(unused_mut)]
        let mut routes = alloc::vec![Self::Scalar];
        #[cfg(feature = "simd")]
        routes.push(Self::Simd);
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        routes.push(Self::X86);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        routes.push(Self::Neon);
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        routes.push(Self::Rvv);
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        routes.push(Self::Armv7);
        routes
    }
}

/// The label of the portable `simd` kernels: `PortableSimd` when `wide`
/// lowers to hardware vectors on this target, otherwise its scalar fallback.
#[cfg(feature = "simd")]
pub(crate) const fn portable_simd_backend() -> CvBackendKind {
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        CvBackendKind::PortableSimd
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Notes that `backend` wrote `pixels` output values (the backend coverage
/// tally of `eidos_frame::backend_tally`).
pub(crate) fn note(backend: CvBackendKind, pixels: usize) {
    eidos_frame::backend_tally::note(backend, pixels);
}
