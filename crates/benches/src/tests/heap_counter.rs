//! The heap counter reads the LD_PRELOAD shim when present and yields empty
//! memory columns when not.

use super::*;
use std::path::{Path, PathBuf};
use std::process::Command;

const CHILD_ENV: &str = "EIDOS_HEAP_COUNTER_CHILD";

fn preloaded() -> bool {
    std::env::var_os("LD_PRELOAD")
        .is_some_and(|value| value.to_string_lossy().contains("heap_counter"))
}

#[test]
fn absent_shim_yields_empty_columns() {
    if preloaded() {
        return;
    }
    assert!(heap_counter().is_none());
    // Without the shim the checkpoint is a no-op and the columns are empty.
    heap_setup_checkpoint();
    assert_eq!(HeapCellStats::csv_fields(None), ",,,,");
    assert_eq!(HEAP_CSV_COLUMNS.split(',').count(), 5);
}

#[test]
fn present_stats_format_all_five_columns() {
    let stats = HeapCellStats {
        setup_bytes: 4096,
        call: HeapCallStats {
            allocs: 3,
            alloc_bytes: 96,
            peak_extra_bytes: 64,
            retained_bytes: -16,
        },
    };
    assert_eq!(HeapCellStats::csv_fields(Some(&stats)), "3,96,64,-16,4096");
}

#[test]
fn call_stats_are_differences_of_snapshots() {
    let before = HeapCounterStats {
        abi_version: HEAP_COUNTER_ABI_VERSION,
        allocs: 10,
        alloc_bytes: 1_000,
        frees: 4,
        live_bytes: 5_000,
        peak_live_bytes: 5_000,
        low_live_bytes: 5_000,
    };
    let after = HeapCounterStats {
        allocs: 13,
        alloc_bytes: 1_300,
        frees: 7,
        live_bytes: 4_900,
        peak_live_bytes: 5_250,
        low_live_bytes: 4_900,
        ..before
    };
    assert_eq!(
        HeapCallStats::between(&before, &after),
        HeapCallStats {
            allocs: 3,
            alloc_bytes: 300,
            peak_extra_bytes: 250,
            retained_bytes: -100,
        }
    );
}

/// Runs only inside the child process started by
/// `preloaded_shim_is_read_by_the_rust_harness`.
#[test]
#[ignore = "runs under LD_PRELOAD from preloaded_shim_is_read_by_the_rust_harness"]
fn preloaded_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let counter = heap_counter().expect("shim preloaded but not detected");
    const BYTES: usize = 1 << 20;
    let ((), call) = counter.measure_call(|| {
        let buffer = std::hint::black_box(vec![1u8; BYTES]);
        drop(buffer);
    });
    assert!(call.allocs >= 1, "{call:?}");
    assert!(call.alloc_bytes >= BYTES as u64, "{call:?}");
    assert!(call.peak_extra_bytes >= BYTES as u64, "{call:?}");
    assert!(
        call.retained_bytes.unsigned_abs() < BYTES as u64,
        "{call:?}"
    );

    // A setup window sees memory kept after the checkpoint.
    heap_setup_checkpoint();
    let kept = std::hint::black_box(vec![2u8; BYTES]);
    assert!(counter.setup_bytes() >= BYTES as u64);
    drop(kept);
    let fields = HeapCellStats::csv_fields(Some(&HeapCellStats {
        setup_bytes: 0,
        call,
    }));
    assert!(fields.split(',').all(|field| !field.is_empty()), "{fields}");
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
#[cfg(target_os = "linux")]
fn preloaded_shim_is_read_by_the_rust_harness() {
    if preloaded() {
        return;
    }
    let exe = std::env::current_exe().expect("test executable path");
    let out_dir = exe
        .parent()
        .and_then(Path::parent)
        .expect("target profile directory")
        .join("heap_counter-test");
    // Cross-compiled test binaries (the CM5 runs them over ssh) have no
    // source tree to build the shim from.
    let script = repo_root().join("tools/heap_counter/build.sh");
    if !script.is_file() {
        eprintln!("skipping: {} is not on this host", script.display());
        return;
    }
    let build = Command::new("bash").arg(&script).arg(&out_dir).output();
    let Ok(build) = build else {
        eprintln!("skipping: bash is unavailable to build the heap counter shim");
        return;
    };
    if !build.status.success() {
        let stderr = String::from_utf8_lossy(&build.stderr);
        if stderr.contains("command not found") {
            eprintln!("skipping: no C compiler for the heap counter shim: {stderr}");
            return;
        }
        panic!("heap counter shim build failed: {stderr}");
    }
    // The build script targets the host. Under an emulator (e.g. aarch64
    // tests run through qemu-user on an x86 host) the shim cannot be
    // preloaded into this process.
    let shim = out_dir.join("libheap_counter.so");
    if !shim_matches_this_target(&shim) {
        eprintln!(
            "skipping: {} was built for another architecture",
            shim.display()
        );
        return;
    }
    let child = Command::new(&exe)
        .args([
            "--exact",
            "tests::heap_counter::preloaded_child",
            "--include-ignored",
            "--test-threads=1",
        ])
        .env("LD_PRELOAD", out_dir.join("libheap_counter.so"))
        .env(CHILD_ENV, "1")
        .output()
        .expect("run preloaded child");
    let stdout = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success(),
        "preloaded child failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&child.stderr)
    );
    assert!(stdout.contains("1 passed"), "child did not run: {stdout}");
}

/// Whether the ELF shared object at `path` targets this test binary's
/// architecture, read from the ELF header's `e_machine` field.
#[cfg(target_os = "linux")]
fn shim_matches_this_target(path: &Path) -> bool {
    let expected: u16 = if cfg!(target_arch = "x86_64") {
        62
    } else if cfg!(target_arch = "aarch64") {
        183
    } else if cfg!(target_arch = "riscv64") {
        243
    } else if cfg!(target_arch = "arm") {
        40
    } else {
        return true;
    };
    std::fs::read(path)
        .ok()
        .and_then(|bytes| bytes.get(18..20).map(|m| u16::from_le_bytes([m[0], m[1]])))
        .is_some_and(|machine| machine == expected)
}
