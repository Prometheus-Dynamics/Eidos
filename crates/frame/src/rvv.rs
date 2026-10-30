//! RISC-V Vector (RVV 1.0) runtime detection behind the opt-in `rvv`
//! feature.
//!
//! The pinned toolchain has no RVV intrinsics and no `v` target feature, so
//! the vector kernels are inline assembly inside `.option arch, +v` blocks in
//! the backend modules. The V extension is optional on RISC-V, so each
//! kernel first asks [`available`], which reads the `V` bit of `AT_HWCAP` once
//! and caches it. Without V the scalar code runs.
#![allow(unsafe_code)]

use core::sync::atomic::{AtomicU8, Ordering};

const UNKNOWN: u8 = 0;
const ABSENT: u8 = 1;
const PRESENT: u8 = 2;

static STATE: AtomicU8 = AtomicU8::new(UNKNOWN);

/// Whether the running core implements the V extension.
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
    let present = hwcap() & (1 << (b'V' - b'A')) != 0;
    STATE.store(if present { PRESENT } else { ABSENT }, Ordering::Relaxed);
    present
}

#[cfg(target_os = "linux")]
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

#[cfg(not(target_os = "linux"))]
fn hwcap() -> core::ffi::c_ulong {
    0
}

#[cfg(test)]
mod tests {
    extern crate std;

    /// The CI lanes set `RVV_EXPECT_V` to `1` or `0` for the core they ask
    /// qemu-user for, so the detected bit follows `-cpu` (AT_HWCAP).
    #[test]
    fn detection_follows_the_emulated_core() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        let want = expect == "1";
        assert_eq!(super::available(), want);
        assert_eq!(super::available(), want);
    }
}
