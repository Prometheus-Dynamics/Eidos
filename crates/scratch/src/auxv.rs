//! Single `AT_HWCAP` reader shared by `eidos-scratch`'s runtime probes
//! (`armv7` NEON and `riscv64` RVV), keeping `eidos-scratch` zero-dependency.
#![allow(unsafe_code)]

/// `AT_HWCAP` of the running process on Linux/Android, or 0 elsewhere.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[cold]
pub(crate) fn at_hwcap() -> u64 {
    const AT_HWCAP: core::ffi::c_ulong = 16;
    unsafe extern "C" {
        fn getauxval(kind: core::ffi::c_ulong) -> core::ffi::c_ulong;
    }
    // SAFETY: `getauxval` reads the process's auxiliary vector and has no
    // memory preconditions.
    u64::from(unsafe { getauxval(AT_HWCAP) })
}

/// `AT_HWCAP` of the running process on Linux/Android, or 0 elsewhere.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
#[cold]
pub(crate) fn at_hwcap() -> u64 {
    0
}
