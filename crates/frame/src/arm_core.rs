//! Which Arm core class the process runs on, for the NEON kernels that have a
//! variant tuned for an in-order core.
//!
//! The NEON kernels were tuned on an out-of-order Cortex-A76, which hides
//! load-use latency and long dependency chains. The in-order Cortex-A53 and
//! A55 do not: they want more independent accumulators and the loads of the
//! next step issued ahead of the arithmetic. [`arm_core`] names the class
//! (read once from the CPU's MIDR, then cached) and the kernels that carry an
//! in-order variant pick it for [`ArmCore::A53`] and [`ArmCore::A55`]; every
//! other core, and every non-Arm target, keeps the one default. There is no
//! knob. [`dotprod`] says whether the `sdot`/`udot` instructions (Armv8.2,
//! present on the A55 but not on the A53 or A72) may be used.
//!
//! Detection needs `std` (the auxiliary vector, `/proc/cpuinfo`, and the
//! runtime feature probe); without it the class is [`ArmCore::Other`] and
//! dot products follow the target's compile-time features.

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

    /// Whether the core issues in order, so the in-order variants apply.
    pub const fn in_order(self) -> bool {
        matches!(self, Self::A53 | Self::A55)
    }

    /// The registry variant name of the tuned kernels for this class.
    pub const fn variant(self) -> Option<&'static str> {
        match self {
            Self::A53 => Some("a53"),
            Self::A55 => Some("a55"),
            _ => None,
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

/// Whether the in-order variants of the NEON kernels apply here: a Cortex-A53
/// or A55.
#[inline]
pub fn in_order() -> bool {
    arm_core().in_order()
}

/// Whether the in-order variants that use `sdot`/`udot` apply here: a
/// Cortex-A55 (the A53 has no dot product).
#[inline]
pub fn in_order_dotprod() -> bool {
    arm_core() == ArmCore::A55 && dotprod()
}

/// Whether the `sdot`/`udot` instructions may run: probed at run time with
/// `std` (cached by std), the target's compile-time features without it.
#[inline]
pub fn dotprod() -> bool {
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

#[cfg(all(feature = "std", target_arch = "aarch64"))]
mod detect {
    use super::ArmCore;
    use std::fs;

    /// `HWCAP_CPUID`: the kernel (or qemu) lets user space read `MIDR_EL1`.
    const HWCAP_CPUID: u64 = 1 << 11;
    const AT_HWCAP: u64 = 16;

    /// The class, or `None` when a file the probe reads could not be read
    /// (a transient error: the caller probes again later).
    pub(super) fn detect() -> Option<ArmCore> {
        let midr = midr_el1();
        if let Ok(Some(midr)) = midr {
            return Some(ArmCore::from_midr(midr));
        }
        match cpuinfo() {
            Ok(Some(class)) => Some(class),
            Ok(None) if midr.is_ok() => Some(ArmCore::Other),
            _ => None,
        }
    }

    /// `MIDR_EL1` of the core the call runs on, when the kernel exposes it
    /// (`Err`: the auxiliary vector could not be read).
    fn midr_el1() -> Result<Option<u64>, ()> {
        let auxv = fs::read("/proc/self/auxv").map_err(|_| ())?;
        let Some(hwcap) = auxv.chunks_exact(16).find_map(|pair| {
            let key = u64::from_ne_bytes(pair[..8].try_into().ok()?);
            let value = u64::from_ne_bytes(pair[8..].try_into().ok()?);
            (key == AT_HWCAP).then_some(value)
        }) else {
            return Ok(None);
        };
        if hwcap & HWCAP_CPUID == 0 {
            return Ok(None);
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
        Ok(Some(midr))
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
        assert_eq!(ArmCore::A55.variant(), Some("a55"));
        assert_eq!(ArmCore::A76.variant(), None);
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
            Ok("cortex-a76") => assert_eq!(arm_core(), ArmCore::A76),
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
