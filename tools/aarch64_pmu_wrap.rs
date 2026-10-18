#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::{
    env,
    ffi::OsString,
    fs,
    io::Write,
    mem,
    os::fd::RawFd,
    os::raw::{c_int, c_long, c_ulong, c_void},
    process::{Command, ExitCode},
};

const SYS_PERF_EVENT_OPEN_AARCH64: c_long = 241;
const SIGCONT: c_int = 18;
const WUNTRACED: c_int = 2;

const PERF_FORMAT_TOTAL_TIME_ENABLED: u64 = 1 << 0;
const PERF_FORMAT_TOTAL_TIME_RUNNING: u64 = 1 << 1;

const PERF_EVENT_IOC_ENABLE: c_ulong = 0x2400;
const PERF_EVENT_IOC_DISABLE: c_ulong = 0x2401;
const PERF_EVENT_IOC_RESET: c_ulong = 0x2403;

const PERF_FLAG_DISABLED: u64 = 1 << 0;
const PERF_FLAG_INHERIT: u64 = 1 << 1;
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
#[derive(Default)]
struct CounterRead {
    value: u64,
    time_enabled: u64,
    time_running: u64,
}

#[derive(Clone, Copy)]
struct EventDef {
    name: &'static str,
    type_: u32,
    config: u64,
}

struct EventFd {
    def: EventDef,
    fd: RawFd,
}

unsafe extern "C" {
    fn syscall(num: c_long, ...) -> c_long;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn kill(pid: c_int, sig: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn close(fd: c_int) -> c_int;
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<u8, String> {
    let mut output = None::<String>;
    let mut command = Vec::<OsString>::new();
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--output" {
            output = Some(
                args.next()
                    .ok_or("missing value for --output")?
                    .to_string_lossy()
                    .into_owned(),
            );
        } else if arg == "--" {
            command.extend(args);
            break;
        } else {
            return Err(usage());
        }
    }
    if command.is_empty() {
        return Err(usage());
    }

    let pmu_type = fs::read_to_string("/sys/bus/event_source/devices/armv8_cortex_a76/type")
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(9);
    let events = [
        EventDef {
            name: "cpu_cycles",
            type_: pmu_type,
            config: 0x0011,
        },
        EventDef {
            name: "inst_retired",
            type_: pmu_type,
            config: 0x0008,
        },
        EventDef {
            name: "br_pred",
            type_: pmu_type,
            config: 0x0012,
        },
        EventDef {
            name: "br_mis_pred",
            type_: pmu_type,
            config: 0x0010,
        },
        EventDef {
            name: "l1d_cache",
            type_: pmu_type,
            config: 0x0004,
        },
        EventDef {
            name: "l1d_cache_refill",
            type_: pmu_type,
            config: 0x0003,
        },
        EventDef {
            name: "l2d_cache",
            type_: pmu_type,
            config: 0x0016,
        },
        EventDef {
            name: "l2d_cache_refill",
            type_: pmu_type,
            config: 0x0017,
        },
        EventDef {
            name: "ll_cache_rd",
            type_: pmu_type,
            config: 0x0036,
        },
        EventDef {
            name: "ll_cache_miss_rd",
            type_: pmu_type,
            config: 0x0037,
        },
        EventDef {
            name: "mem_access",
            type_: pmu_type,
            config: 0x0013,
        },
        EventDef {
            name: "stall_frontend",
            type_: pmu_type,
            config: 0x0023,
        },
        EventDef {
            name: "stall_backend",
            type_: pmu_type,
            config: 0x0024,
        },
        EventDef {
            name: "dtlb_walk",
            type_: pmu_type,
            config: 0x0034,
        },
        EventDef {
            name: "itlb_walk",
            type_: pmu_type,
            config: 0x0035,
        },
    ];

    let mut child = Command::new("/bin/sh")
        .arg("-c")
        .arg("kill -STOP $$; exec \"$@\"")
        .arg("aarch64-pmu-child")
        .args(&command)
        .spawn()
        .map_err(|err| format!("failed to spawn child: {err}"))?;
    let child_pid = child.id() as c_int;
    let mut status = 0;
    let waited = unsafe { waitpid(child_pid, &mut status, WUNTRACED) };
    if waited < 0 {
        return Err("waitpid failed before profiling".into());
    }
    if !wif_stopped(status) {
        return Err("child did not stop before profiling".into());
    }

    let mut opened = Vec::<EventFd>::new();
    for def in events {
        match open_event(child_pid, def) {
            Ok(fd) => opened.push(EventFd { def, fd }),
            Err(err) => eprintln!("warning: failed to open event {}: {err}", def.name),
        }
    }
    if opened.is_empty() {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no PMU events opened".into());
    }

    for event in &opened {
        unsafe {
            ioctl(event.fd, PERF_EVENT_IOC_RESET, 0);
            ioctl(event.fd, PERF_EVENT_IOC_ENABLE, 0);
        }
    }
    if unsafe { kill(child_pid, SIGCONT) } != 0 {
        return Err("failed to continue child".into());
    }
    let exit_status = child
        .wait()
        .map_err(|err| format!("failed to wait for child: {err}"))?;
    for event in &opened {
        unsafe {
            ioctl(event.fd, PERF_EVENT_IOC_DISABLE, 0);
        }
    }

    let mut writer: Box<dyn Write> = if let Some(path) = output {
        Box::new(fs::File::create(&path).map_err(|err| format!("failed to create {path}: {err}"))?)
    } else {
        Box::new(std::io::stdout())
    };
    writeln!(writer, "event,raw,scaled,time_enabled_ns,time_running_ns")
        .map_err(|err| format!("failed to write output: {err}"))?;
    for event in opened {
        let value = read_counter(event.fd)?;
        let scaled = if value.time_running > 0 && value.time_enabled > value.time_running {
            value.value as f64 * value.time_enabled as f64 / value.time_running as f64
        } else {
            value.value as f64
        };
        writeln!(
            writer,
            "{},{},{:.3},{},{}",
            event.def.name, value.value, scaled, value.time_enabled, value.time_running
        )
        .map_err(|err| format!("failed to write output: {err}"))?;
        unsafe {
            close(event.fd);
        }
    }

    Ok(exit_status.code().unwrap_or(1) as u8)
}

fn usage() -> String {
    "usage: aarch64_pmu_wrap [--output counters.csv] -- command [args...]".into()
}

fn open_event(pid: c_int, def: EventDef) -> Result<RawFd, String> {
    let mut attr = PerfEventAttr {
        type_: def.type_,
        size: mem::size_of::<PerfEventAttr>() as u32,
        config: def.config,
        sample_period_or_freq: 0,
        sample_type: 0,
        read_format: PERF_FORMAT_TOTAL_TIME_ENABLED | PERF_FORMAT_TOTAL_TIME_RUNNING,
        flags: PERF_FLAG_DISABLED
            | PERF_FLAG_INHERIT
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
            pid,
            -1,
            -1,
            0 as c_ulong,
        )
    };
    if fd < 0 {
        Err(std::io::Error::last_os_error().to_string())
    } else {
        Ok(fd as RawFd)
    }
}

fn read_counter(fd: RawFd) -> Result<CounterRead, String> {
    let mut value = CounterRead::default();
    let read_bytes = unsafe {
        read(
            fd,
            &mut value as *mut CounterRead as *mut c_void,
            mem::size_of::<CounterRead>(),
        )
    };
    if read_bytes != mem::size_of::<CounterRead>() as isize {
        Err(format!(
            "failed to read counter: {}",
            std::io::Error::last_os_error()
        ))
    } else {
        Ok(value)
    }
}

fn wif_stopped(status: c_int) -> bool {
    (status & 0xff) == 0x7f
}
