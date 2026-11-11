//! Which class of Arm core the process runs on, for the NEON kernels that
//! carry a variant for it.
//!
//! Two classes, not per-chip tuning ([`CoreClass`]): the small in-order
//! cores (Cortex-A53, A55) and everything else, the wide out-of-order cores
//! (A72, A76 and up) and every core this module does not know. The NEON
//! kernels were tuned on an out-of-order Cortex-A76, which hides load-use
//! latency and long dependency chains; the in-order cores do not, and want
//! more independent accumulators and the next step's loads issued ahead of
//! the arithmetic. A kernel carries an in-order variant only where that pays
//! on the in-order cores' models; where one version is as good on both, it is
//! the one kernel.
//!
//! [`core_class`] is the class: read once from the CPU's MIDR
//! ([`arm_core`]), then cached; an unknown core is
//! [`CoreClass::OutOfOrder`], which runs the default kernels. Kernels ask
//! [`in_order`] (and [`in_order_dotprod`] for a variant using `sdot`/`udot`,
//! Armv8.2, present on the A55 but not on the A53 or A72). There is no knob:
//! the CPU decides. The one override is [`with_core_class`], for tests and
//! benches: it forces a class (and can hide dot products) on the calling
//! thread for the length of a closure, so both variants are measured and
//! checked against scalar on one machine.
//!
//! Detection needs `std` (the auxiliary vector, `/proc/cpuinfo`, and the
//! runtime feature probe); without it the class is
//! [`CoreClass::OutOfOrder`] and dot products follow the target's
//! compile-time features.

#![allow(unsafe_code)]

/// The core classes the kernels distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmCore {
    /// Any other core (Cortex-A76, A72, big out-of-order cores, non-Arm).
    Other,
    /// Cortex-A53: in order, dual issue, no dot product.
    A53,
    /// Cortex-A55: in order, dual issue, dot product and half precision.
    A55,
    /// Cortex-A72: out of order, no dot product.
    A72,
    /// Cortex-A76: out of order, dot product.
    A76,
}

impl ArmCore {
    /// The class of an Arm `implementer` (MIDR bits 31:24) and `part` number
    /// (bits 15:4).
    pub const fn from_midr_fields(implementer: u32, part: u32) -> Self {
        if implementer != 0x41 {
            return Self::Other;
        }
        match part {
            0xd03 => Self::A53,
            0xd05 => Self::A55,
            0xd08 => Self::A72,
            0xd0b => Self::A76,
            _ => Self::Other,
        }
    }

    /// The class of a MIDR_EL1 value.
    pub const fn from_midr(midr: u64) -> Self {
        Self::from_midr_fields(((midr >> 24) & 0xff) as u32, ((midr >> 4) & 0xfff) as u32)
    }

    /// The class of this core: in order for the A53 and A55, out of order
    /// for every other core, known or not.
    pub const fn class(self) -> CoreClass {
        match self {
            Self::A53 | Self::A55 => CoreClass::InOrder,
            Self::Other | Self::A72 | Self::A76 => CoreClass::OutOfOrder,
        }
    }

    /// Whether the core issues in order, so the in-order variants apply.
    pub const fn in_order(self) -> bool {
        matches!(self.class(), CoreClass::InOrder)
    }
}

/// The two classes of core the NEON kernels distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreClass {
    /// Wide out-of-order cores (Cortex-A72, A76 and up), every core not
    /// known here, and every non-Arm target: the default kernels.
    OutOfOrder,
    /// Small in-order dual-issue cores (Cortex-A53, A55): the in-order
    /// variants where a kernel has one.
    InOrder,
}

impl CoreClass {
    /// The registry name of the class's kernel variants (their own matrix
    /// column, `neon64[inorder]`); `None` for the default kernels.
    pub const fn variant(self) -> Option<&'static str> {
        match self {
            Self::InOrder => Some("inorder"),
            Self::OutOfOrder => None,
        }
    }
}

/// The core class this process runs on (see the module docs), cached after
/// the first call. On a big.LITTLE part it is the class of the core the first
/// call ran on. A probe that could not read the system's files (a transient
/// error) is not cached: the class is [`ArmCore::Other`] meanwhile and the
/// probe runs again after a backoff capped at 8 s.
#[inline]
pub fn arm_core() -> ArmCore {
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        static PROBE: CoreProbe = CoreProbe::new();
        static ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        PROBE.class(
            || {
                ORIGIN
                    .get_or_init(std::time::Instant::now)
                    .elapsed()
                    .as_millis() as u64
            },
            detect::detect,
        )
    }
    #[cfg(not(all(feature = "std", target_arch = "aarch64")))]
    {
        ArmCore::Other
    }
}

/// The cached class and the backoff of a probe that failed.
#[cfg(any(test, all(feature = "std", target_arch = "aarch64")))]
struct CoreProbe {
    /// 0: not probed; 1-5: the class; 6: failed, retried at `retry_ms`.
    code: core::sync::atomic::AtomicU8,
    failures: core::sync::atomic::AtomicU32,
    retry_ms: core::sync::atomic::AtomicU64,
}

#[cfg(any(test, all(feature = "std", target_arch = "aarch64")))]
impl CoreProbe {
    const FAILED: u8 = 6;
    const FIRST_MS: u64 = 250;
    const CAP_MS: u64 = 8000;

    const fn new() -> Self {
        Self {
            code: core::sync::atomic::AtomicU8::new(0),
            failures: core::sync::atomic::AtomicU32::new(0),
            retry_ms: core::sync::atomic::AtomicU64::new(0),
        }
    }

    /// The class: cached, or probed by `detect` (`None`: it could not read)
    /// when not yet known or when a failed probe's backoff has passed by
    /// `now_ms` (read only then).
    fn class(&self, now_ms: impl Fn() -> u64, detect: impl FnOnce() -> Option<ArmCore>) -> ArmCore {
        use core::sync::atomic::Ordering::Relaxed;
        let code = self.code.load(Relaxed);
        match code {
            1 => return ArmCore::Other,
            2 => return ArmCore::A53,
            3 => return ArmCore::A55,
            4 => return ArmCore::A72,
            5 => return ArmCore::A76,
            Self::FAILED if now_ms() < self.retry_ms.load(Relaxed) => return ArmCore::Other,
            _ => {}
        }
        match detect() {
            Some(found) => {
                self.code.store(
                    match found {
                        ArmCore::Other => 1,
                        ArmCore::A53 => 2,
                        ArmCore::A55 => 3,
                        ArmCore::A72 => 4,
                        ArmCore::A76 => 5,
                    },
                    Relaxed,
                );
                found
            }
            None => {
                let failures = self.failures.fetch_add(1, Relaxed).saturating_add(1);
                let wait = (Self::FIRST_MS << (failures - 1).min(16)).min(Self::CAP_MS);
                self.retry_ms.store(now_ms().saturating_add(wait), Relaxed);
                self.code.store(Self::FAILED, Relaxed);
                ArmCore::Other
            }
        }
    }
}

/// The class of core this process runs on: the class of [`arm_core`], or
/// the class [`with_core_class`] forces on this thread.
#[inline]
pub fn core_class() -> CoreClass {
    #[cfg(feature = "std")]
    if let Some(class) = forced::class() {
        return class;
    }
    arm_core().class()
}

/// Whether the in-order variants of the NEON kernels apply here: a Cortex-A53
/// or A55 (or the class is forced in order).
#[inline]
pub fn in_order() -> bool {
    core_class() == CoreClass::InOrder
}

/// Whether the in-order variants that use `sdot`/`udot` apply here: an
/// in-order core with dot products, a Cortex-A55 (the A53 has none).
#[inline]
pub fn in_order_dotprod() -> bool {
    in_order() && dotprod()
}

/// Runs `run` with the core class forced to `class` on the calling thread,
/// and dot products hidden unless `dotprod` (they never appear where the CPU
/// lacks them), then restores what was in force before, also when `run`
/// panics. For tests and benches only: it lets one machine run and check
/// every class's variants (a Cortex-A76 the in-order kernels, any aarch64
/// test host both). Production code never calls it; the CPU picks the class.
#[cfg(feature = "std")]
pub fn with_core_class<R>(class: CoreClass, dotprod: bool, run: impl FnOnce() -> R) -> R {
    forced::with(class, dotprod, run)
}

/// Whether the `sdot`/`udot` instructions may run: probed at run time with
/// `std` (cached by std), the target's compile-time features without it;
/// never while [`with_core_class`] hides them.
#[inline]
pub fn dotprod() -> bool {
    #[cfg(feature = "std")]
    if forced::dotprod_hidden() {
        return false;
    }
    detected_dotprod()
}

#[inline]
fn detected_dotprod() -> bool {
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        std::arch::is_aarch64_feature_detected!("dotprod")
    }
    #[cfg(all(not(feature = "std"), target_arch = "aarch64"))]
    {
        cfg!(target_feature = "dotprod")
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        false
    }
}

/// The class (and dot product) override of [`with_core_class`], per thread.
#[cfg(feature = "std")]
mod forced {
    use super::CoreClass;
    use std::cell::Cell;

    /// 0: nothing forced; else `CLASS_SET`, the class bit, and `DOT_HIDDEN`.
    const CLASS_SET: u8 = 1;
    const IN_ORDER: u8 = 2;
    const DOT_HIDDEN: u8 = 4;

    std::thread_local! {
        static FORCED: Cell<u8> = const { Cell::new(0) };
    }

    #[inline]
    fn state() -> u8 {
        FORCED.try_with(Cell::get).unwrap_or(0)
    }

    #[inline]
    pub(super) fn class() -> Option<CoreClass> {
        let state = state();
        if state & CLASS_SET == 0 {
            return None;
        }
        Some(if state & IN_ORDER != 0 {
            CoreClass::InOrder
        } else {
            CoreClass::OutOfOrder
        })
    }

    #[inline]
    pub(super) fn dotprod_hidden() -> bool {
        state() & DOT_HIDDEN != 0
    }

    pub(super) fn with<R>(class: CoreClass, dotprod: bool, run: impl FnOnce() -> R) -> R {
        /// Puts the previous state back, on return or unwind.
        struct Restore(u8);
        impl Drop for Restore {
            fn drop(&mut self) {
                FORCED.with(|f| f.set(self.0));
            }
        }
        let mut state = CLASS_SET;
        if class == CoreClass::InOrder {
            state |= IN_ORDER;
        }
        if !dotprod {
            state |= DOT_HIDDEN;
        }
        let _restore = Restore(FORCED.with(|f| f.replace(state)));
        run()
    }
}

#[cfg(all(feature = "std", target_arch = "aarch64"))]
mod detect {
    use super::ArmCore;
    use std::fs;

    /// `HWCAP_CPUID`: the kernel (or qemu) lets user space read `MIDR_EL1`.
    const HWCAP_CPUID: u64 = 1 << 11;

    /// The class, or `None` when a file the probe reads could not be read
    /// (a transient error: the caller probes again later).
    pub(super) fn detect() -> Option<ArmCore> {
        if let Some(midr) = midr_el1() {
            return Some(ArmCore::from_midr(midr));
        }
        match cpuinfo() {
            Ok(Some(class)) => Some(class),
            Ok(None) => Some(ArmCore::Other),
            Err(()) => None,
        }
    }

    /// `MIDR_EL1` of the core the call runs on, when the kernel exposes it.
    fn midr_el1() -> Option<u64> {
        if crate::auxv::hwcap() & HWCAP_CPUID == 0 {
            return None;
        }
        let midr: u64;
        // SAFETY: with `HWCAP_CPUID` set the kernel emulates this read of an
        // identification register at EL0; the instruction touches no memory.
        unsafe {
            core::arch::asm!(
                "mrs {0}, midr_el1",
                out(reg) midr,
                options(nomem, nostack, preserves_flags)
            );
        }
        Some(midr)
    }

    /// The class of the core the process last ran on, from `/proc/cpuinfo`
    /// (`Err`: the file could not be read).
    fn cpuinfo() -> Result<Option<ArmCore>, ()> {
        let text = fs::read_to_string("/proc/cpuinfo").map_err(|_| ())?;
        Ok(classify(&text))
    }

    fn classify(text: &str) -> Option<ArmCore> {
        let want = last_processor();
        let (mut processor, mut implementer, mut part) = (None, None, None);
        let mut first = None;
        let parse = |v: &str| {
            let v = v.trim();
            u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()
        };
        let mut finish = |processor: Option<u32>, implementer: Option<u32>, part: Option<u32>| {
            let class = ArmCore::from_midr_fields(implementer?, part?);
            first.get_or_insert(class);
            (processor? == want?).then_some(class)
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "processor" => {
                    if let Some(class) = finish(processor, implementer, part) {
                        return Some(class);
                    }
                    processor = value.trim().parse().ok();
                    (implementer, part) = (None, None);
                }
                "CPU implementer" => implementer = parse(value),
                "CPU part" => part = parse(value),
                _ => {}
            }
        }
        finish(processor, implementer, part).or(first)
    }

    /// The CPU the process last ran on (field 39 of `/proc/self/stat`).
    fn last_processor() -> Option<u32> {
        let stat = fs::read_to_string("/proc/self/stat").ok()?;
        // The command name (field 2) may hold spaces and parentheses; the
        // fields after the last `)` start at field 3.
        let rest = &stat[stat.rfind(')')? + 1..];
        rest.split_whitespace().nth(36)?.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe that could not read is tried again after its backoff (250,
    /// 500, 1000 ms, capped at 8 s), never cached as a fact; once it reads,
    /// its class is cached.
    #[test]
    fn a_failed_core_probe_is_tried_again_after_its_backoff() {
        use core::cell::Cell;
        let probe = CoreProbe::new();
        let now = Cell::new(0u64);
        let probes = Cell::new(0u32);
        let class = |fails: bool| {
            probe.class(
                || now.get(),
                || {
                    probes.set(probes.get() + 1);
                    (!fails).then_some(ArmCore::A55)
                },
            )
        };
        let mut tries = Vec::new();
        for ms in 0..20_000u64 {
            now.set(ms);
            let before = probes.get();
            let got = class(probes.get() < 6);
            if probes.get() > before {
                tries.push(ms);
            }
            if probes.get() <= 6 {
                assert_eq!(got, ArmCore::Other);
            }
        }
        assert_eq!(tries, [0, 250, 750, 1750, 3750, 7750, 15_750]);
        assert_eq!(class(false), ArmCore::A55);
        assert_eq!(probes.get(), 7, "a cached class is probed again");
        assert!((5000..=10_000).contains(&CoreProbe::CAP_MS));
    }

    #[test]
    fn midr_part_numbers() {
        // Cortex-A55 r2p0, A53 r0p4, A76 r4p1, A72 r0p3.
        assert_eq!(ArmCore::from_midr(0x4100_d052), ArmCore::A55);
        assert_eq!(ArmCore::from_midr(0x4100_d034), ArmCore::A53);
        assert_eq!(ArmCore::from_midr(0x4140_d0b1), ArmCore::A76);
        assert_eq!(ArmCore::from_midr(0x4100_d083), ArmCore::A72);
        // Another implementer with an A55 part number is not an A55.
        assert_eq!(ArmCore::from_midr(0x5100_d052), ArmCore::Other);
        assert!(ArmCore::A53.in_order() && ArmCore::A55.in_order());
        assert!(!ArmCore::A76.in_order() && !ArmCore::Other.in_order());
        assert_eq!(ArmCore::A72.class(), CoreClass::OutOfOrder);
        assert_eq!(ArmCore::A55.class().variant(), Some("inorder"));
        assert_eq!(ArmCore::A76.class().variant(), None);
    }

    /// The override forces the class and hides dot products on this thread
    /// only, nests, never shows dot products the CPU lacks, and is undone
    /// on return and on a panic.
    #[cfg(feature = "std")]
    #[test]
    fn a_forced_class_holds_on_its_thread_until_it_returns() {
        let (class, dot) = (core_class(), dotprod());
        with_core_class(CoreClass::InOrder, true, || {
            assert!(in_order());
            assert_eq!(dotprod(), dot, "never shows what the CPU lacks");
            assert_eq!(in_order_dotprod(), dot);
            with_core_class(CoreClass::OutOfOrder, false, || {
                assert!(!in_order() && !dotprod() && !in_order_dotprod());
            });
            assert!(in_order());
            let other = std::thread::spawn(core_class).join().unwrap();
            assert_eq!(other, class, "another thread keeps the CPU's class");
        });
        let unwound = std::panic::catch_unwind(|| {
            with_core_class(CoreClass::InOrder, false, || panic!("inside"))
        });
        assert!(unwound.is_err());
        assert_eq!((core_class(), dotprod()), (class, dot));
    }

    /// Under `QEMU_CPU=cortex-a55` (or `cortex-a53`) the class is read from
    /// the emulated MIDR, so the in-order variants run in every test.
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    #[test]
    fn qemu_cpu_selects_its_class() {
        match std::env::var("QEMU_CPU").as_deref() {
            Ok("cortex-a55") => {
                assert_eq!(arm_core(), ArmCore::A55);
                assert!(in_order() && in_order_dotprod());
            }
            Ok("cortex-a53") => {
                assert_eq!(arm_core(), ArmCore::A53);
                assert!(in_order() && !in_order_dotprod());
            }
            Ok("cortex-a76") => {
                assert_eq!(arm_core(), ArmCore::A76);
                assert_eq!(core_class(), CoreClass::OutOfOrder);
            }
            Ok("cortex-a72") => assert_eq!(arm_core(), ArmCore::A72),
            _ => {}
        }
    }

    #[test]
    fn detection_is_stable() {
        assert_eq!(arm_core(), arm_core());
        #[cfg(not(target_arch = "aarch64"))]
        assert_eq!(arm_core(), ArmCore::Other);
    }
}
