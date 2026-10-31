//! 32-bit ARM (ARMv7-A) NEON runtime detection behind the opt-in `neon`
//! feature.
//!
//! On `aarch64` NEON is part of the base ISA and the `neon` kernels use the
//! `core::arch::aarch64` intrinsics. On 32-bit ARM the pinned toolchain has no
//! stable NEON intrinsics and no stable `neon` target feature, so the armv7
//! kernels are inline assembly blocks that start with `.fpu neon`. NEON is
//! optional on ARMv7, so each kernel first asks [`available`], which reads the
//! `HWCAP_NEON` bit of `AT_HWCAP` once and caches it. Without NEON the scalar
//! code runs. The backend is Linux only (`target_os = "linux"`): that is where
//! the detection comes from, and it keeps the bare-metal M-profile targets
//! (also `target_arch = "arm"`, no NEON) on the scalar code when a firmware
//! build turns `neon` on.
//!
//! The compiler does not track NEON registers across asm blocks, so every
//! armv7 kernel keeps a whole row loop inside one block and declares the
//! registers it uses as clobbers. Declare them as `d` registers, never as
//! `q`: without the `neon` target feature a `qN` clobber does not mark the
//! aliased `d`/`s` registers as clobbered, and a float the compiler keeps in
//! `s16`-`s31` (callee-saved `d8`-`d15`) across the block is then corrupted.
#![allow(unsafe_code)]

#[doc(hidden)]
pub mod neon;

use core::sync::atomic::{AtomicU8, Ordering};

const UNKNOWN: u8 = 0;
const ABSENT: u8 = 1;
const PRESENT: u8 = 2;

static STATE: AtomicU8 = AtomicU8::new(UNKNOWN);

/// Whether the running core implements NEON (Advanced SIMD).
#[inline]
pub fn available() -> bool {
    match STATE.load(Ordering::Relaxed) {
        PRESENT => true,
        ABSENT => false,
        _ => detect(),
    }
}

#[cold]
fn detect() -> bool {
    /// `HWCAP_NEON` from `<asm/hwcap.h>` (32-bit ARM).
    const HWCAP_NEON: core::ffi::c_ulong = 1 << 12;
    let present = hwcap() & HWCAP_NEON != 0 && !disabled_by_env();
    STATE.store(if present { PRESENT } else { ABSENT }, Ordering::Relaxed);
    present
}

/// `EIDOS_ARMV7_NEON=0` (or `off`, `false`, `no`) keeps the armv7 kernels off
/// on a NEON core: the scalar fallback on the same binary, for A/B timing on
/// the device and for the fallback test lanes (qemu-user has no ARMv7 core
/// with the 32 VFP registers but without NEON, and the toolchain's runtime
/// needs those registers). Read once, with the detection; without `std` there
/// is no environment and the kernels follow the hardware bit.
fn disabled_by_env() -> bool {
    #[cfg(feature = "std")]
    {
        std::env::var_os("EIDOS_ARMV7_NEON").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "0"
                || value.eq_ignore_ascii_case("off")
                || value.eq_ignore_ascii_case("false")
                || value.eq_ignore_ascii_case("no")
        })
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

fn hwcap() -> core::ffi::c_ulong {
    /// `AT_HWCAP` from `<linux/auxvec.h>`.
    const AT_HWCAP: core::ffi::c_ulong = 16;
    unsafe extern "C" {
        fn getauxval(kind: core::ffi::c_ulong) -> core::ffi::c_ulong;
    }
    // SAFETY: `getauxval` reads the process's auxiliary vector and has no
    // other preconditions.
    unsafe { getauxval(AT_HWCAP) }
}

#[cfg(test)]
mod tests {
    extern crate std;

    /// The CI lanes set `ARM_EXPECT_NEON` to `1` or `0` for the lane they run
    /// (a NEON core, or `EIDOS_ARMV7_NEON=0`), so detection follows the lane.
    #[test]
    fn detection_follows_the_emulated_core() {
        let Ok(expect) = std::env::var("ARM_EXPECT_NEON") else {
            return;
        };
        let want = expect == "1";
        assert_eq!(super::available(), want);
        assert_eq!(super::available(), want);
    }
}
