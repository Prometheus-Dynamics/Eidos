//! Hardware counters of the calling thread, user mode only, through
//! Linux's `perf_event_open`.
//!
//! This file is the whole hardware-counter backend of the stage metrics:
//! [`HwCounters::open`], [`HwCounters::read`], [`Metric`] and
//! [`HwSample`] are all the rest of the harness uses, so a Lemnos
//! perf-counter API replaces this one file.
//!
//! The counters are one perf event group (read together, one `read` call
//! per sample), counting this thread in user mode only (`exclude_kernel`,
//! `exclude_hv`), so `perf_event_paranoid` up to 2 allows them without
//! privileges. The events per architecture:
//!
//! | Metric | x86_64 (AMD Zen 3) | aarch64 (Arm PMUv3, Cortex-A76) |
//! | --- | --- | --- |
//! | instructions, cycles | generic hardware events | generic hardware events |
//! | L1D fill lines | `ls_any_fills_from_sys`, every source (0x44/0x5f) | `L1D_CACHE_REFILL` (0x03) |
//! | L2 fill lines | - | `L2D_CACHE_REFILL` (0x17) |
//! | DRAM read lines | `ls_any_fills_from_sys` from DRAM (0x44/0x48) + `l2_pf_miss_l2_l3` (0x72/0xff) | `L3D_CACHE_REFILL` (0x2a) |
//! | L2 write-back lines | - | `L2D_CACHE_WB` (0x18) |
//! | bus accesses | - | `BUS_ACCESS` (0x19) |
//!
//! Line counts are 64-byte lines. An x86 CPU other than Zen 3 gets the
//! instructions and cycles only (its raw event codes differ). When the PMU
//! cannot hold the whole group (the NMI watchdog takes a counter on some
//! machines) the last events are dropped until it fits;
//! [`HwCounters::metrics`] says which remain.

#![allow(unsafe_code)]

use std::os::raw::{c_int, c_long, c_ulong};

/// What a counter measures; the index of its value in [`HwSample::values`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Instructions = 0,
    Cycles = 1,
    /// 64-byte lines filled into the L1 data cache (from L2 or beyond).
    L1dFillLines = 2,
    /// 64-byte lines filled into L2 (from L3 or DRAM).
    L2FillLines = 3,
    /// 64-byte lines read from DRAM (L3 misses).
    DramReadLines = 4,
    /// 64-byte lines written back out of L2.
    L2WritebackLines = 5,
    /// Bus accesses beyond the core's own caches.
    BusAccesses = 6,
    /// Retired branch instructions ([`EventSet::Branches`] only).
    Branches = 7,
    /// Mispredicted branches ([`EventSet::Branches`] only).
    BranchMisses = 8,
}

/// Number of [`Metric`]s.
pub const METRICS: usize = 9;

/// Every metric, in index order.
pub const ALL_METRICS: [Metric; METRICS] = [
    Metric::Instructions,
    Metric::Cycles,
    Metric::L1dFillLines,
    Metric::L2FillLines,
    Metric::DramReadLines,
    Metric::L2WritebackLines,
    Metric::BusAccesses,
    Metric::Branches,
    Metric::BranchMisses,
];

impl Metric {
    /// Column name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Instructions => "instructions",
            Self::Cycles => "cycles",
            Self::L1dFillLines => "l1d_fill_lines",
            Self::L2FillLines => "l2_fill_lines",
            Self::DramReadLines => "dram_read_lines",
            Self::L2WritebackLines => "l2_wb_lines",
            Self::BusAccesses => "bus_accesses",
            Self::Branches => "branches",
            Self::BranchMisses => "branch_misses",
        }
    }
}

/// Counter values since [`HwCounters::open`], by [`Metric`] index (0 for
/// the metrics this machine does not count), plus the group's enabled and
/// running time (equal unless the kernel multiplexed the group).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HwSample {
    pub values: [u64; METRICS],
    pub time_enabled: u64,
    pub time_running: u64,
}

const PERF_TYPE_HARDWARE: u32 = 0;
const PERF_TYPE_RAW: u32 = 4;
const PERF_COUNT_HW_CPU_CYCLES: u64 = 0;
const PERF_COUNT_HW_INSTRUCTIONS: u64 = 1;
const PERF_COUNT_HW_BRANCH_INSTRUCTIONS: u64 = 4;
const PERF_COUNT_HW_BRANCH_MISSES: u64 = 5;
const PERF_FORMAT_TOTAL_TIME_ENABLED: u64 = 1 << 0;
const PERF_FORMAT_TOTAL_TIME_RUNNING: u64 = 1 << 1;
const PERF_FORMAT_GROUP: u64 = 1 << 3;
const ATTR_DISABLED: u64 = 1 << 0;
const ATTR_EXCLUDE_KERNEL: u64 = 1 << 5;
const ATTR_EXCLUDE_HV: u64 = 1 << 6;
const PERF_FLAG_FD_CLOEXEC: c_ulong = 1 << 3;
const PERF_EVENT_IOC_ENABLE: c_ulong = 0x2400;
const PERF_EVENT_IOC_RESET: c_ulong = 0x2403;
const PERF_IOC_FLAG_GROUP: c_ulong = 1;

/// `struct perf_event_attr` up to `sig_data` (`PERF_ATTR_SIZE_VER8`); the
/// bit flags are the `flags` word.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PerfEventAttr {
    type_: u32,
    size: u32,
    config: u64,
    sample_period: u64,
    sample_type: u64,
    read_format: u64,
    flags: u64,
    wakeup_events: u32,
    bp_type: u32,
    config1: u64,
    config2: u64,
    branch_sample_type: u64,
    sample_regs_user: u64,
    sample_stack_user: u32,
    clockid: i32,
    sample_regs_intr: u64,
    aux_watermark: u32,
    sample_max_stack: u16,
    reserved_2: u16,
    aux_sample_size: u32,
    reserved_3: u32,
    sig_data: u64,
}

/// One perf event: its type and config, and the metric it adds to.
#[derive(Clone, Copy)]
struct Event {
    type_: u32,
    config: u64,
    metric: Metric,
}

const fn hw(config: u64, metric: Metric) -> Event {
    Event {
        type_: PERF_TYPE_HARDWARE,
        config,
        metric,
    }
}

const fn raw(config: u64, metric: Metric) -> Event {
    Event {
        type_: PERF_TYPE_RAW,
        config,
        metric,
    }
}

/// Which group of events to open: the PMU holds only a few at once, so the
/// branch events are a group of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventSet {
    /// Instructions, cycles and the cache-line and DRAM events (the stage
    /// metrics' group).
    Memory,
    /// Instructions, cycles, retired branches and mispredicted branches.
    Branches,
}

/// The events of a set on this machine, most important first (the group is
/// cut from the end when it does not fit).
fn events(set: EventSet) -> Vec<Event> {
    if set == EventSet::Branches {
        return vec![
            hw(PERF_COUNT_HW_INSTRUCTIONS, Metric::Instructions),
            hw(PERF_COUNT_HW_CPU_CYCLES, Metric::Cycles),
            hw(PERF_COUNT_HW_BRANCH_MISSES, Metric::BranchMisses),
            hw(PERF_COUNT_HW_BRANCH_INSTRUCTIONS, Metric::Branches),
        ];
    }
    let mut list = vec![
        hw(PERF_COUNT_HW_INSTRUCTIONS, Metric::Instructions),
        hw(PERF_COUNT_HW_CPU_CYCLES, Metric::Cycles),
    ];
    if cfg!(target_arch = "aarch64") {
        list.extend([
            raw(0x03, Metric::L1dFillLines),
            raw(0x2a, Metric::DramReadLines),
            raw(0x17, Metric::L2FillLines),
            raw(0x18, Metric::L2WritebackLines),
            raw(0x19, Metric::BusAccesses),
        ]);
    } else if cfg!(target_arch = "x86_64") && is_amd_zen3() {
        list.extend([
            raw(0x5f44, Metric::L1dFillLines),
            raw(0x4844, Metric::DramReadLines),
            raw(0xff72, Metric::DramReadLines),
        ]);
    }
    list
}

/// AMD family 0x19 (Zen 3 and Zen 4 share these event codes), from
/// `/proc/cpuinfo`.
fn is_amd_zen3() -> bool {
    let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") else {
        return false;
    };
    let entry = |key: &str| {
        info.lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| line.split(':').nth(1))
            .map(|value| value.trim().to_string())
    };
    entry("vendor_id").as_deref() == Some("AuthenticAMD")
        && entry("cpu family").as_deref() == Some("25")
}

/// A group of user-mode hardware counters on the calling thread.
pub struct HwCounters {
    fds: Vec<c_int>,
    metrics: Vec<Metric>,
}

impl HwCounters {
    /// Opens and starts this machine's counters on the calling thread.
    /// Errors when not even the instruction counter opens (no PMU, or
    /// `perf_event_paranoid` above 2).
    pub fn open() -> Result<Self, String> {
        Self::open_set(EventSet::Memory)
    }

    /// Opens and starts one [`EventSet`] on the calling thread (see
    /// [`HwCounters::open`]).
    pub fn open_set(set: EventSet) -> Result<Self, String> {
        let mut list = events(set);
        loop {
            match Self::open_group(&list) {
                Ok(counters) if counters.fits() => return Ok(counters),
                Ok(_) | Err(_) if list.len() > 1 => {
                    list.pop();
                }
                Ok(_) => return Err("the PMU cannot schedule the instruction counter".into()),
                Err(error) => return Err(error),
            }
        }
    }

    fn open_group(list: &[Event]) -> Result<Self, String> {
        let mut counters = Self {
            fds: Vec::with_capacity(list.len()),
            metrics: Vec::with_capacity(list.len()),
        };
        for event in list {
            let leader = counters.fds.first().copied().unwrap_or(-1);
            let attr = PerfEventAttr {
                type_: event.type_,
                size: std::mem::size_of::<PerfEventAttr>() as u32,
                config: event.config,
                read_format: PERF_FORMAT_GROUP
                    | PERF_FORMAT_TOTAL_TIME_ENABLED
                    | PERF_FORMAT_TOTAL_TIME_RUNNING,
                flags: ATTR_EXCLUDE_KERNEL
                    | ATTR_EXCLUDE_HV
                    | if leader < 0 { ATTR_DISABLED } else { 0 },
                ..PerfEventAttr::default()
            };
            // SAFETY: `attr` is a valid, initialised `perf_event_attr` of
            // the size it states and outlives the call; the other arguments
            // are plain integers (this thread, any CPU, the group leader).
            let fd = unsafe {
                libc::syscall(
                    libc::SYS_perf_event_open,
                    &raw const attr,
                    0 as c_int,
                    -1 as c_int,
                    leader,
                    PERF_FLAG_FD_CLOEXEC,
                )
            };
            if fd < 0 {
                let error = std::io::Error::last_os_error();
                return Err(format!(
                    "perf_event_open(type {}, config {:#x}): {error}",
                    event.type_, event.config
                ));
            }
            counters.fds.push(fd as c_int);
            counters.metrics.push(event.metric);
        }
        let leader = counters.fds[0];
        // SAFETY: `leader` is an open perf event fd; these ioctls take an
        // integer argument.
        unsafe {
            libc::ioctl(leader, PERF_EVENT_IOC_RESET as _, PERF_IOC_FLAG_GROUP);
            libc::ioctl(leader, PERF_EVENT_IOC_ENABLE as _, PERF_IOC_FLAG_GROUP);
        }
        Ok(counters)
    }

    /// Whether the group ran: some work, then a read that shows running
    /// time (a group the PMU cannot hold never runs).
    fn fits(&self) -> bool {
        let mut x = 0u64;
        for i in 0..100_000u64 {
            x = std::hint::black_box(x.wrapping_mul(31).wrapping_add(i));
        }
        let sample = self.read();
        sample.time_running > 0 && sample.values[Metric::Instructions as usize] > 0
    }

    /// The metrics counted, in group order.
    pub fn metrics(&self) -> &[Metric] {
        &self.metrics
    }

    /// The counters now (one `read` of the group).
    #[inline]
    pub fn read(&self) -> HwSample {
        // nr, time_enabled, time_running, then one value per event.
        let mut buffer = [0u64; 3 + 16];
        let len = (3 + self.fds.len()) * 8;
        // SAFETY: `buffer` has room for `len` bytes (at most 16 events are
        // opened) and the leader fd is open.
        let got = unsafe { libc::read(self.fds[0], buffer.as_mut_ptr().cast(), len) };
        let mut sample = HwSample::default();
        if got as c_long != len as c_long {
            return sample;
        }
        sample.time_enabled = buffer[1];
        sample.time_running = buffer[2];
        for (metric, value) in self.metrics.iter().zip(&buffer[3..]) {
            sample.values[*metric as usize] += value;
        }
        sample
    }
}

impl Drop for HwCounters {
    fn drop(&mut self) {
        for &fd in self.fds.iter().rev() {
            // SAFETY: each fd was opened by `open_group` and is closed once.
            unsafe {
                libc::close(fd);
            }
        }
    }
}
