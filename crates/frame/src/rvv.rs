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

/// Bits of `riscv_hwprobe`'s `RISCV_HWPROBE_KEY_IMA_EXT_0` (Linux
/// `<asm/hwprobe.h>`).
const EXT_ZBA: u64 = 1 << 3;
const EXT_ZBB: u64 = 1 << 4;
const EXT_ZBS: u64 = 1 << 5;
/// Cached extension bits, `PROBED` set once read.
const PROBED: u64 = 1 << 63;
static EXTENSIONS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

fn extensions() -> u64 {
    let bits = EXTENSIONS.load(Ordering::Relaxed);
    if bits & PROBED != 0 {
        return bits;
    }
    let bits = probe_extensions() | PROBED;
    EXTENSIONS.store(bits, Ordering::Relaxed);
    bits
}

/// Whether the running core implements Zba (shifted adds for addressing).
/// Read once from the kernel's `riscv_hwprobe` and cached; kernels compiled
/// with `#[target_feature(enable = "zba")]` run only where it is true.
#[inline]
pub fn zba() -> bool {
    extensions() & EXT_ZBA != 0
}

/// Whether the running core implements Zbb (`cpop`, `ctz`, `clz`, `min`,
/// `max`, `andn`, `rev8`, ...).
#[inline]
pub fn zbb() -> bool {
    extensions() & EXT_ZBB != 0
}

/// Whether the running core implements Zbs (single-bit set, clear, invert
/// and extract).
#[inline]
pub fn zbs() -> bool {
    extensions() & EXT_ZBS != 0
}

#[cfg(target_os = "linux")]
#[cold]
fn probe_extensions() -> u64 {
    /// `__NR_riscv_hwprobe`.
    const RISCV_HWPROBE: usize = 258;
    /// `RISCV_HWPROBE_KEY_IMA_EXT_0`.
    const KEY_IMA_EXT_0: i64 = 4;
    let mut pair: [u64; 2] = [KEY_IMA_EXT_0 as u64, 0];
    let ret: isize;
    // SAFETY: `riscv_hwprobe(pairs, 1, 0, NULL, 0)` writes only the value
    // of the one key/value pair it is given (a kernel without the call
    // returns -ENOSYS and writes nothing).
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("a0") pair.as_mut_ptr() as isize => ret,
            in("a1") 1usize,
            in("a2") 0usize,
            in("a3") 0usize,
            in("a4") 0usize,
            in("a7") RISCV_HWPROBE,
            options(nostack),
        );
    }
    // A key the kernel does not know comes back as -1.
    if ret != 0 || pair[0] as i64 != KEY_IMA_EXT_0 {
        return 0;
    }
    pair[1] & (EXT_ZBA | EXT_ZBB | EXT_ZBS)
}

#[cfg(not(target_os = "linux"))]
fn probe_extensions() -> u64 {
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

    /// `RVV_EXPECT_ZB` (`1` or `0`) gives the Zba/Zbb/Zbs the emulated core
    /// has (qemu's `rv64` has all three unless `-cpu` turns them off).
    #[test]
    fn bitmanip_detection_follows_the_emulated_core() {
        let Ok(expect) = std::env::var("RVV_EXPECT_ZB") else {
            return;
        };
        let want = expect == "1";
        assert_eq!(
            (super::zba(), super::zbb(), super::zbs()),
            (want, want, want)
        );
    }
}
