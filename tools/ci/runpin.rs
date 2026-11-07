//! `runpin`: the board-side launcher of `tools/ci/aarch64-native.sh`.
//!
//! ```text
//! runpin DIR CPUS SECONDS CMD [ARGS...]
//! ```
//!
//! Changes into DIR, pins itself to CPUS (a list such as `0-3` or `0,2`),
//! arms a SIGALRM after SECONDS (0: none) and execs CMD. The alarm survives
//! the exec, so a hung test binary dies with status 128+14. The board's
//! busybox has neither taskset nor timeout; this one static binary stands in
//! for both. The script builds it with the workspace toolchain:
//!
//! ```text
//! rustc -O --edition 2024 --target aarch64-unknown-linux-musl -C linker=rust-lld runpin.rs
//! ```

use std::ffi::{CString, c_char, c_int, c_uint};
use std::process::exit;

unsafe extern "C" {
    fn sched_setaffinity(pid: c_int, size: usize, mask: *const u64) -> c_int;
    fn alarm(seconds: c_uint) -> c_uint;
    fn execv(path: *const c_char, argv: *const *const c_char) -> c_int;
}

fn fail(what: &str) -> ! {
    eprintln!("runpin: {what}: {}", std::io::Error::last_os_error());
    exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: runpin DIR CPUS SECONDS CMD [ARGS...]");
        exit(2);
    }
    if std::env::set_current_dir(&args[1]).is_err() {
        fail("chdir");
    }
    let mut mask = [0u64; 16];
    for part in args[2].split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) else {
            eprintln!("runpin: bad cpu list {}", args[2]);
            exit(2);
        };
        for cpu in a..=b.min(1023) {
            mask[cpu / 64] |= 1 << (cpu % 64);
        }
    }
    // SAFETY: the mask outlives the call and its size is passed with it.
    if unsafe { sched_setaffinity(0, size_of_val(&mask), mask.as_ptr()) } != 0 {
        fail("sched_setaffinity");
    }
    let seconds: c_uint = args[3].parse().unwrap_or(0);
    let argv: Vec<CString> = args[4..]
        .iter()
        .map(|a| CString::new(a.as_str()).expect("no NUL in arguments"))
        .collect();
    let mut ptrs: Vec<*const c_char> = argv.iter().map(|a| a.as_ptr()).collect();
    ptrs.push(std::ptr::null());
    // SAFETY: both calls take plain values; execv gets a NULL-terminated
    // array of valid C strings that live until it returns (on failure).
    unsafe {
        alarm(seconds);
        execv(ptrs[0], ptrs.as_ptr());
    }
    fail("exec")
}
