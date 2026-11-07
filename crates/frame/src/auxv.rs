//! The kernel's `AT_HWCAP` word, the one reader the runtime detections share
//! (the RVV `V` bit, armv7 `HWCAP_NEON`, aarch64 `HWCAP_CPUID`). Each caller
//! reads it once and caches what it derives.
#![allow(unsafe_code)]

/// `AT_HWCAP` of the running process, or 0 off Linux and Android.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn hwcap() -> u64 {
    /// `AT_HWCAP` from `<linux/auxvec.h>`.
    const AT_HWCAP: core::ffi::c_ulong = 16;
    unsafe extern "C" {
        fn getauxval(kind: core::ffi::c_ulong) -> core::ffi::c_ulong;
    }
    // `c_ulong` is 32 bits on armv7, so the widening is not useless there.
    #[allow(clippy::useless_conversion)]
    // SAFETY: `getauxval` reads the process's auxiliary vector and has no
    // other preconditions.
    u64::from(unsafe { getauxval(AT_HWCAP) })
}

/// `AT_HWCAP` of the running process, or 0 off Linux and Android.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(crate) fn hwcap() -> u64 {
    0
}
