//! 32-bit ARM NEON support for the bitset row scans: runtime detection and
//! the three aarch64 intrinsics `neon.rs` uses. eidos-scratch depends on no
//! other Eidos crate, so this is a small copy of `eidos_frame::armv7`: the
//! same `HWCAP_NEON` check (cached), the same `EIDOS_ARMV7_NEON=0` test
//! override (feature `backend-test-override`), and the
//! same `dreg`-operand asm form of the intrinsics (a 128-bit value is two
//! `f64` halves the compiler keeps in VFP `d` registers).
#![allow(unsafe_code, non_camel_case_types)]

use core::arch::asm;
use core::sync::atomic::{AtomicU8, Ordering};

static STATE: AtomicU8 = AtomicU8::new(0);

/// Whether the running core implements NEON (test lanes with
/// `backend-test-override` can turn it off with `EIDOS_ARMV7_NEON=0`).
#[inline]
pub(crate) fn available() -> bool {
    match STATE.load(Ordering::Relaxed) {
        2 => true,
        1 => false,
        _ => detect(),
    }
}

#[cold]
fn detect() -> bool {
    const AT_HWCAP: core::ffi::c_ulong = 16;
    const HWCAP_NEON: core::ffi::c_ulong = 1 << 12;
    unsafe extern "C" {
        fn getauxval(kind: core::ffi::c_ulong) -> core::ffi::c_ulong;
    }
    // SAFETY: `getauxval` reads the process's auxiliary vector.
    let hwcap = unsafe { getauxval(AT_HWCAP) };
    #[cfg(feature = "backend-test-override")]
    let off = std::env::var_os("EIDOS_ARMV7_NEON").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "0"
            || value.eq_ignore_ascii_case("off")
            || value.eq_ignore_ascii_case("false")
            || value.eq_ignore_ascii_case("no")
    });
    #[cfg(not(feature = "backend-test-override"))]
    let off = false;
    let present = hwcap & HWCAP_NEON != 0 && !off;
    STATE.store(if present { 2 } else { 1 }, Ordering::Relaxed);
    present
}

/// A 128-bit NEON value: its two 64-bit halves, low first.
#[derive(Clone, Copy)]
pub(crate) struct uint8x16_t(f64, f64);

/// # Safety
/// `p` is valid for 16 byte reads and NEON is [`available`].
#[inline(always)]
pub(crate) unsafe fn vld1q_u8(p: *const u8) -> uint8x16_t {
    let (o0, o1): (f64, f64);
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.8 {{{o0}}}, [{p}]!",
            "vld1.8 {{{o1}}}, [{p}]",
            p = inout(reg) p => _, o0 = out(dreg) o0, o1 = out(dreg) o1,
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    uint8x16_t(o0, o1)
}

/// `$pair` folds the halves, then three pairwise steps leave the result in
/// lane 0.
macro_rules! reduce {
    ($name:ident, $pair:literal, $step:literal) => {
        /// # Safety
        /// NEON is [`available`].
        #[inline(always)]
        pub(crate) unsafe fn $name(a: uint8x16_t) -> u8 {
            let r: u32;
            unsafe {
                asm!(
                    ".fpu neon",
                    concat!($pair, " d16, {a0}, {a1}"),
                    concat!($step, " d16, d16, d16"),
                    concat!($step, " d16, d16, d16"),
                    concat!($step, " d16, d16, d16"),
                    "vmov.u8 {r}, d16[0]",
                    a0 = in(dreg) a.0, a1 = in(dreg) a.1, r = out(reg) r, out("d16") _,
                    options(pure, nomem, nostack, preserves_flags),
                );
            }
            r as u8
        }
    };
}
reduce!(vmaxvq_u8, "vmax.u8", "vpmax.u8");
reduce!(vminvq_u8, "vmin.u8", "vpmin.u8");
