#![allow(unsafe_code)]

use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    mem,
    os::{
        fd::RawFd,
        raw::{c_int, c_long, c_ulong, c_void},
    },
    path::Path,
};

const SYS_PERF_EVENT_OPEN_AARCH64: c_long = 241;
const PERF_FORMAT_TOTAL_TIME_ENABLED: u64 = 1 << 0;
const PERF_FORMAT_TOTAL_TIME_RUNNING: u64 = 1 << 1;
const PERF_EVENT_IOC_ENABLE: c_ulong = 0x2400;
const PERF_EVENT_IOC_DISABLE: c_ulong = 0x2401;
const PERF_EVENT_IOC_RESET: c_ulong = 0x2403;
const PERF_IOC_FLAG_GROUP: c_ulong = 1;
const PERF_FLAG_DISABLED: u64 = 1 << 0;
const PERF_FLAG_EXCLUDE_KERNEL: u64 = 1 << 5;
const PERF_FLAG_EXCLUDE_HV: u64 = 1 << 6;

#[repr(C)]
#[derive(Clone, Copy)]
struct PerfEventAttr {
    type_: u32,
    size: u32,
    config: u64,
    sample_period_or_freq: u64,
    sample_type: u64,
    read_format: u64,
    flags: u64,
    wakeup_events_or_watermark: u32,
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

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CounterRead {
    value: u64,
    time_enabled: u64,
    time_running: u64,
}

#[derive(Clone, Copy)]
struct EventDef {
    name: &'static str,
    config: u64,
}

struct EventFd {
    def: EventDef,
    tid: i32,
    fd: RawFd,
    baseline: CounterRead,
    delta: CounterRead,
}

struct ThreadGroup {
    tid: i32,
    leader_fd: RawFd,
}

pub struct LoadedCallPmu {
    defs: Vec<EventDef>,
    events: Vec<EventFd>,
    groups: Vec<ThreadGroup>,
    writer: BufWriter<File>,
}

unsafe extern "C" {
    fn syscall(num: c_long, ...) -> c_long;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn close(fd: c_int) -> c_int;
}

impl LoadedCallPmu {
    pub fn open(path: &Path) -> Result<Self, String> {
        let pmu_type_path = "/sys/bus/event_source/devices/armv8_cortex_a76/type";
        let pmu_type = fs::read_to_string(pmu_type_path)
            .map_err(|error| format!("read {pmu_type_path}: {error}"))?
            .trim()
            .parse::<u32>()
            .map_err(|error| format!("parse {pmu_type_path}: {error}"))?;
        let defs = selected_event_defs()?;
        if defs.len() > 5 {
            return Err(format!(
                "loaded-call PMU requested {} events; use at most five per run",
                defs.len()
            ));
        }
        let tids = current_tids()?;
        let expected_threads = env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(2);
        if tids.len() != expected_threads {
            return Err(format!(
                "loaded-call PMU expected {expected_threads} threads, found {}: {tids:?}",
                tids.len()
            ));
        }
        let mut events = Vec::new();
        let mut groups = Vec::new();
        for tid in tids {
            let mut leader_fd = -1;
            for &def in &defs {
                let fd = match open_event(pmu_type, tid, leader_fd, def) {
                    Ok(fd) => fd,
                    Err(error) => {
                        close_events(&events);
                        return Err(format!(
                            "open loaded-call PMU event {} for tid {}: {}",
                            def.name, tid, error
                        ));
                    }
                };
                if leader_fd < 0 {
                    leader_fd = fd;
                }
                events.push(EventFd {
                    def,
                    tid,
                    fd,
                    baseline: CounterRead::default(),
                    delta: CounterRead::default(),
                });
            }
            groups.push(ThreadGroup { tid, leader_fd });
        }
        let main_tid = std::process::id() as i32;
        groups.sort_by_key(|group| group.tid == main_tid);
        let mut writer = BufWriter::new(
            File::create(path)
                .map_err(|error| format!("create loaded-call PMU report {path:?}: {error}"))?,
        );
        writeln!(
            writer,
            "label,event,raw,scaled,time_enabled_ns,time_running_ns,min_running_ratio,thread_count"
        )
        .map_err(|error| format!("write loaded-call PMU header: {error}"))?;
        Ok(Self {
            defs,
            events,
            groups,
            writer,
        })
    }

    pub fn start(&mut self) -> Result<(), String> {
        for group in &self.groups {
            if unsafe { ioctl(group.leader_fd, PERF_EVENT_IOC_RESET, PERF_IOC_FLAG_GROUP) } != 0 {
                return Err(format!(
                    "reset PMU group tid {}: {}",
                    group.tid,
                    std::io::Error::last_os_error()
                ));
            }
        }
        for event in &mut self.events {
            event.baseline = read_counter(event.fd)?;
            event.delta = CounterRead::default();
        }
        for group in &self.groups {
            if unsafe { ioctl(group.leader_fd, PERF_EVENT_IOC_ENABLE, PERF_IOC_FLAG_GROUP) } != 0 {
                return Err(format!(
                    "enable PMU group tid {}: {}",
                    group.tid,
                    std::io::Error::last_os_error()
                ));
            }
        }
        Ok(())
    }

    pub fn finish(&mut self, label: &str) -> Result<(), String> {
        for group in self.groups.iter().rev() {
            if unsafe { ioctl(group.leader_fd, PERF_EVENT_IOC_DISABLE, PERF_IOC_FLAG_GROUP) } != 0 {
                return Err(format!(
                    "disable PMU group tid {}: {}",
                    group.tid,
                    std::io::Error::last_os_error()
                ));
            }
        }
        for event in &mut self.events {
            event.delta = counter_delta(read_counter(event.fd)?, event.baseline)?;
            if event.delta.time_running == 0 {
                return Err(format!(
                    "PMU event {} did not run for tid {}",
                    event.def.name, event.tid
                ));
            }
        }

        for &def in &self.defs {
            let mut raw = 0u64;
            let mut scaled = 0.0f64;
            let mut enabled = 0u64;
            let mut running = 0u64;
            let mut min_running_ratio = 1.0f64;
            let mut threads = 0usize;
            for event in self
                .events
                .iter()
                .filter(|event| event.def.name == def.name)
            {
                let value = event.delta;
                raw = raw.saturating_add(value.value);
                enabled = enabled.saturating_add(value.time_enabled);
                running = running.saturating_add(value.time_running);
                scaled +=
                    value.value as f64 * value.time_enabled as f64 / value.time_running as f64;
                min_running_ratio = min_running_ratio
                    .min(value.time_running as f64 / value.time_enabled.max(1) as f64);
                threads += 1;
            }
            writeln!(
                self.writer,
                "{label},{},{raw},{scaled:.3},{enabled},{running},{min_running_ratio:.6},{threads}",
                def.name
            )
            .map_err(|error| format!("write loaded-call PMU row: {error}"))?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.writer
            .flush()
            .map_err(|error| format!("flush loaded-call PMU report: {error}"))
    }
}

fn selected_event_defs() -> Result<Vec<EventDef>, String> {
    let Some(value) = env::var_os("EIDOS_LOADED_CALL_PMU_EVENTS") else {
        return Ok(EVENT_DEFS.to_vec());
    };
    let value = value.to_string_lossy();
    let mut defs = Vec::new();
    for name in value
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        let Some(def) = EVENT_DEFS.iter().copied().find(|def| def.name == name) else {
            return Err(format!("unknown loaded-call PMU event: {name}"));
        };
        if !defs
            .iter()
            .any(|selected: &EventDef| selected.name == def.name)
        {
            defs.push(def);
        }
    }
    if defs.is_empty() {
        Err("loaded-call PMU event selection is empty".into())
    } else {
        Ok(defs)
    }
}

impl Drop for LoadedCallPmu {
    fn drop(&mut self) {
        close_events(&self.events);
    }
}

const EVENT_DEFS: [EventDef; 15] = [
    EventDef {
        name: "cpu_cycles",
        config: 0x0011,
    },
    EventDef {
        name: "inst_retired",
        config: 0x0008,
    },
    EventDef {
        name: "br_pred",
        config: 0x0012,
    },
    EventDef {
        name: "br_mis_pred",
        config: 0x0010,
    },
    EventDef {
        name: "l1d_cache",
        config: 0x0004,
    },
    EventDef {
        name: "l1d_cache_refill",
        config: 0x0003,
    },
    EventDef {
        name: "l2d_cache",
        config: 0x0016,
    },
    EventDef {
        name: "l2d_cache_refill",
        config: 0x0017,
    },
    EventDef {
        name: "ll_cache_rd",
        config: 0x0036,
    },
    EventDef {
        name: "ll_cache_miss_rd",
        config: 0x0037,
    },
    EventDef {
        name: "mem_access",
        config: 0x0013,
    },
    EventDef {
        name: "stall_frontend",
        config: 0x0023,
    },
    EventDef {
        name: "stall_backend",
        config: 0x0024,
    },
    EventDef {
        name: "dtlb_walk",
        config: 0x0034,
    },
    EventDef {
        name: "itlb_walk",
        config: 0x0035,
    },
];

fn current_tids() -> Result<Vec<i32>, String> {
    let mut tids = fs::read_dir("/proc/self/task")
        .map_err(|error| format!("read /proc/self/task: {error}"))?
        .filter_map(|entry| {
            entry
                .ok()?
                .file_name()
                .to_string_lossy()
                .parse::<i32>()
                .ok()
        })
        .collect::<Vec<_>>();
    tids.sort_unstable();
    if tids.is_empty() {
        return Err("loaded-call PMU found no process threads".into());
    }
    Ok(tids)
}

fn open_event(pmu_type: u32, tid: i32, group_fd: RawFd, def: EventDef) -> Result<RawFd, String> {
    let mut attr = PerfEventAttr {
        type_: pmu_type,
        size: mem::size_of::<PerfEventAttr>() as u32,
        config: def.config,
        sample_period_or_freq: 0,
        sample_type: 0,
        read_format: PERF_FORMAT_TOTAL_TIME_ENABLED | PERF_FORMAT_TOTAL_TIME_RUNNING,
        flags: (if group_fd < 0 { PERF_FLAG_DISABLED } else { 0 })
            | PERF_FLAG_EXCLUDE_KERNEL
            | PERF_FLAG_EXCLUDE_HV,
        wakeup_events_or_watermark: 0,
        bp_type: 0,
        config1: 0,
        config2: 0,
        branch_sample_type: 0,
        sample_regs_user: 0,
        sample_stack_user: 0,
        clockid: 0,
        sample_regs_intr: 0,
        aux_watermark: 0,
        sample_max_stack: 0,
        reserved_2: 0,
        aux_sample_size: 0,
        reserved_3: 0,
        sig_data: 0,
    };
    let fd = unsafe {
        syscall(
            SYS_PERF_EVENT_OPEN_AARCH64,
            &mut attr as *mut PerfEventAttr,
            tid,
            -1,
            group_fd,
            0 as c_ulong,
        )
    };
    if fd < 0 {
        Err(std::io::Error::last_os_error().to_string())
    } else {
        Ok(fd as RawFd)
    }
}

fn counter_delta(after: CounterRead, before: CounterRead) -> Result<CounterRead, String> {
    Ok(CounterRead {
        value: after
            .value
            .checked_sub(before.value)
            .ok_or("PMU counter value moved backwards")?,
        time_enabled: after
            .time_enabled
            .checked_sub(before.time_enabled)
            .ok_or("PMU enabled time moved backwards")?,
        time_running: after
            .time_running
            .checked_sub(before.time_running)
            .ok_or("PMU running time moved backwards")?,
    })
}

fn close_events(events: &[EventFd]) {
    for event in events {
        unsafe {
            close(event.fd);
        }
    }
}

fn read_counter(fd: RawFd) -> Result<CounterRead, String> {
    let mut value = CounterRead::default();
    let read_size = unsafe {
        read(
            fd,
            (&mut value as *mut CounterRead).cast::<c_void>(),
            mem::size_of::<CounterRead>(),
        )
    };
    if read_size != mem::size_of::<CounterRead>() as isize {
        Err(format!(
            "read PMU counter: {}",
            std::io::Error::last_os_error()
        ))
    } else {
        Ok(value)
    }
}
