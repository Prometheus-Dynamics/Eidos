//! Which kernels a crate was built with, so a consumer can check that its
//! own build has the fast paths its target offers: the default build is
//! portable scalar Rust, and nothing else says so (cargo shows a
//! dependency's build warnings to no one).

/// The kernels a crate of Eidos was compiled with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimdPath {
    /// Portable Rust only (the default build).
    Portable,
    /// AArch64 or ARMv7 NEON (the `neon` feature on an ARM target).
    Neon,
    /// x86 SSE/AVX2 (the `x86` feature on an x86 target).
    X86,
    /// RISC-V vector (the `rvv` feature on a RISC-V target).
    Rvv,
}

impl SimdPath {
    /// The kernels Eidos has for the target being compiled and that every
    /// core of it runs: NEON on aarch64, SSE/AVX2 (chosen at run time) on
    /// x86_64; `None` where the target has none for every core.
    pub const fn target_fast_path() -> Option<SimdPath> {
        if cfg!(target_arch = "aarch64") {
            Some(SimdPath::Neon)
        } else if cfg!(target_arch = "x86_64") {
            Some(SimdPath::X86)
        } else {
            None
        }
    }

    /// The feature name that selects these kernels.
    pub const fn feature(self) -> &'static str {
        match self {
            SimdPath::Portable => "(none)",
            SimdPath::Neon => "neon",
            SimdPath::X86 => "x86",
            SimdPath::Rvv => "rvv",
        }
    }
}

/// The [`SimdPath`] of the crate this expands in, from its own `neon`, `x86`
/// and `rvv` features and the target: `pub const SIMD_PATH: SimdPath =
/// eidos_core::simd_path!();`.
#[macro_export]
macro_rules! simd_path {
    () => {
        if cfg!(all(
            feature = "neon",
            any(target_arch = "aarch64", target_arch = "arm")
        )) {
            $crate::SimdPath::Neon
        } else if cfg!(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        )) {
            $crate::SimdPath::X86
        } else if cfg!(all(
            feature = "rvv",
            any(target_arch = "riscv64", target_arch = "riscv32")
        )) {
            $crate::SimdPath::Rvv
        } else {
            $crate::SimdPath::Portable
        }
    };
}
