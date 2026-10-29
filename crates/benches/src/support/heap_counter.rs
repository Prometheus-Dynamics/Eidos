//! Optional heap measurement through the `tools/heap_counter` LD_PRELOAD shim.
//!
//! The shim is never linked. [`heap_counter`] looks up its two exported
//! functions with `dlsym(RTLD_DEFAULT, ...)` once per process; when the shim is
//! not preloaded (or on a non-Linux target) it returns `None`, and callers skip
//! every heap probe so timing and behavior stay exactly as without it.
//!
//! The OpenCV runner (`tools/myra_ops_opencv5_matrix.cpp`) mirrors this module
//! so both implementations are measured by the same mechanism.

use std::sync::OnceLock;

/// ABI version the shim reports in [`HeapCounterStats::abi_version`].
pub(crate) const HEAP_COUNTER_ABI_VERSION: u64 = 1;

/// Mirror of `struct heap_counter_stats` in `tools/heap_counter/heap_counter.h`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeapCounterStats {
    pub abi_version: u64,
    pub allocs: u64,
    pub alloc_bytes: u64,
    pub frees: u64,
    pub live_bytes: u64,
    pub peak_live_bytes: u64,
    pub low_live_bytes: u64,
}

/// Heap activity of exactly one untimed operation call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeapCallStats {
    /// Allocation calls made during the call.
    pub allocs: u64,
    /// Bytes requested by those allocation calls.
    pub alloc_bytes: u64,
    /// Peak live bytes during the call minus live bytes before it.
    pub peak_extra_bytes: u64,
    /// Live bytes after the call minus live bytes before it.
    pub retained_bytes: i64,
}

impl HeapCallStats {
    /// Derives call statistics from a snapshot taken right after
    /// [`HeapCounter::reset_peak`] and one taken after the call.
    #[must_use]
    pub fn between(before: &HeapCounterStats, after: &HeapCounterStats) -> Self {
        Self {
            allocs: after.allocs.saturating_sub(before.allocs),
            alloc_bytes: after.alloc_bytes.saturating_sub(before.alloc_bytes),
            peak_extra_bytes: after.peak_live_bytes.saturating_sub(before.live_bytes),
            retained_bytes: after.live_bytes as i64 - before.live_bytes as i64,
        }
    }
}

/// Per-cell heap result emitted as the matrix CSV memory columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeapCellStats {
    /// Live-heap growth from the low-water mark since the previous cell (or
    /// source checkpoint) to the end of warmup: op construction, destination
    /// allocation, and scratch the operation keeps after warmup.
    pub setup_bytes: u64,
    /// The single untimed probe call made after the timed samples.
    pub call: HeapCallStats,
}

/// Provenance definition of the memory columns. The OpenCV runner emits the
/// identical string and the orchestrator checks that both agree.
pub const HEAP_PROBE_DEFINITION: &str = "one untimed call after the timed samples;\
heap_allocs and heap_alloc_bytes count allocation calls and requested bytes during it;\
heap_peak_extra_bytes=peak live minus live before it;\
heap_retained_bytes=live after minus live before it;\
heap_setup_bytes=live after warmup minus the low-water live since the previous cell or source checkpoint;\
live bytes use malloc_usable_size";

/// CSV header fragment for the memory columns, in emission order.
pub const HEAP_CSV_COLUMNS: &str =
    "heap_allocs,heap_alloc_bytes,heap_peak_extra_bytes,heap_retained_bytes,heap_setup_bytes";

impl HeapCellStats {
    /// Formats the memory columns; `None` yields the five empty fields.
    #[must_use]
    pub fn csv_fields(stats: Option<&Self>) -> String {
        match stats {
            Some(stats) => format!(
                "{},{},{},{},{}",
                stats.call.allocs,
                stats.call.alloc_bytes,
                stats.call.peak_extra_bytes,
                stats.call.retained_bytes,
                stats.setup_bytes,
            ),
            None => ",,,,".to_owned(),
        }
    }
}

type SnapshotFn = unsafe extern "C" fn(*mut HeapCounterStats);
type ResetPeakFn = unsafe extern "C" fn();

/// Handle to the preloaded shim's exported functions.
#[derive(Clone, Copy, Debug)]
pub struct HeapCounter {
    snapshot: SnapshotFn,
    reset_peak: ResetPeakFn,
}

impl HeapCounter {
    /// Current process-wide counters.
    #[must_use]
    #[allow(unsafe_code)]
    pub fn snapshot(&self) -> HeapCounterStats {
        let mut stats = HeapCounterStats::default();
        // SAFETY: `snapshot` is the shim's `heap_counter_snapshot`, whose ABI
        // version was checked in `detect`; it writes one `HeapCounterStats`
        // through the valid, exclusive pointer.
        unsafe { (self.snapshot)(&raw mut stats) };
        stats
    }

    /// Resets the peak and low watermarks to the current live bytes.
    #[allow(unsafe_code)]
    pub fn reset_peak(&self) {
        // SAFETY: `reset_peak` is the shim's `heap_counter_reset_peak`, which
        // takes no arguments and only stores to its own atomics.
        unsafe { (self.reset_peak)() };
    }

    /// Live-heap growth since the low-water mark of the current window.
    #[must_use]
    pub fn setup_bytes(&self) -> u64 {
        let stats = self.snapshot();
        stats.live_bytes.saturating_sub(stats.low_live_bytes)
    }

    /// Runs `call` once between two snapshots and reports its heap activity.
    /// The watermarks are reset afterwards so the next setup window starts
    /// after this call.
    pub fn measure_call<R>(&self, call: impl FnOnce() -> R) -> (R, HeapCallStats) {
        self.reset_peak();
        let before = self.snapshot();
        let result = call();
        let after = self.snapshot();
        self.reset_peak();
        (result, HeapCallStats::between(&before, &after))
    }

    #[cfg(target_os = "linux")]
    #[allow(unsafe_code)]
    fn detect() -> Option<Self> {
        use std::ffi::{c_char, c_void};

        unsafe extern "C" {
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        }
        // glibc and musl both define RTLD_DEFAULT as the null handle.
        let lookup = |name: &std::ffi::CStr| {
            // SAFETY: RTLD_DEFAULT (null) is a valid pseudo-handle and `name`
            // is a NUL-terminated C string that outlives the call.
            let symbol = unsafe { dlsym(std::ptr::null_mut(), name.as_ptr()) };
            (!symbol.is_null()).then_some(symbol)
        };
        let snapshot = lookup(c"heap_counter_snapshot")?;
        let reset_peak = lookup(c"heap_counter_reset_peak")?;
        // SAFETY: both symbols come from tools/heap_counter, whose C
        // prototypes match these function-pointer types exactly.
        let counter = unsafe {
            Self {
                snapshot: std::mem::transmute::<*mut c_void, SnapshotFn>(snapshot),
                reset_peak: std::mem::transmute::<*mut c_void, ResetPeakFn>(reset_peak),
            }
        };
        (counter.snapshot().abi_version == HEAP_COUNTER_ABI_VERSION).then_some(counter)
    }

    #[cfg(not(target_os = "linux"))]
    fn detect() -> Option<Self> {
        None
    }
}

/// The preloaded heap counter, or `None` when the shim is not loaded.
#[must_use]
pub fn heap_counter() -> Option<HeapCounter> {
    static COUNTER: OnceLock<Option<HeapCounter>> = OnceLock::new();
    *COUNTER.get_or_init(HeapCounter::detect)
}

/// Starts a new setup window: resets the watermarks so the next cell's
/// `setup_bytes` excludes what was built before this point (for example a
/// source frame shared by several cells). No-op without the shim.
pub fn heap_setup_checkpoint() {
    if let Some(counter) = heap_counter() {
        counter.reset_peak();
    }
}
