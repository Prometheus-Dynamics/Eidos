//! Per-stage hardware metrics of a bench run (the `stage-metrics` feature,
//! Linux only): instructions, cycles, cache-line fills and DRAM traffic from
//! the CPU's counters ([`perf_counters`]), heap allocations from a counting
//! global allocator ([`CountingAlloc`]), wall time, and the analytic bytes a
//! bench says a stage needs ([`needed`]).
//!
//! The stage boundaries are the pipelines' own (`eidos_core::stage_probe`,
//! which this feature turns on): [`start`] installs the probe, and every
//! enter/leave reads the counters. Each stage is recorded under its path
//! (`map.process/tag detect/tag.mask`): `self` is the stage minus its
//! child stages, `incl` all of it. A bench wraps each frame in a top-level
//! scope, counts frames with [`frame_done`] and writes the table with
//! [`write_csv`] (see `docs/stage-metrics.md`).
//!
//! Every boundary costs one `read` of the counter group; [`write_csv`]
//! reports the measured cost of an empty enter/leave pair so it can be
//! judged against the stages.
//!
//! A bench using this module installs the allocator itself:
//!
//! ```ignore
//! #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
//! #[global_allocator]
//! static ALLOC: eidos_benches::stage_metrics::CountingAlloc =
//!     eidos_benches::stage_metrics::CountingAlloc;
//! ```

#![allow(unsafe_code)]

pub mod perf_counters;

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use eidos_core::stage_probe::{self, StageEdge};
use perf_counters::{ALL_METRICS, HwCounters, METRICS, Metric};

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);

/// The global allocator of a stage-metrics bench: `System`, counting the
/// allocation calls and the bytes they ask for (`realloc` counts as one
/// allocation of the new size), as the zero-allocation tests' counting
/// allocators do.
pub struct CountingAlloc;

#[inline(always)]
fn note(bytes: usize) {
    ALLOCS.fetch_add(1, Ordering::Relaxed);
    ALLOC_BYTES.fetch_add(bytes as u64, Ordering::Relaxed);
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping is two
// relaxed atomic adds, which never allocate.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(layout.size());
        // SAFETY: forwarded unchanged.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(new_size);
        // SAFETY: forwarded unchanged; `ptr` came from `System` with `layout`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Allocation calls and requested bytes since the process started, as
/// counted by [`CountingAlloc`] (zero when it is not the global allocator).
pub fn alloc_totals() -> (u64, u64) {
    (
        ALLOCS.load(Ordering::Relaxed),
        ALLOC_BYTES.load(Ordering::Relaxed),
    )
}

/// Everything measured over a span: wall time, the hardware metrics,
/// allocations, and the analytic bytes the bench declared.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    pub wall_ns: u64,
    pub hw: [u64; METRICS],
    pub allocs: u64,
    pub alloc_bytes: u64,
}

impl Counts {
    fn add(&mut self, other: &Self) {
        self.wall_ns += other.wall_ns;
        for (a, b) in self.hw.iter_mut().zip(&other.hw) {
            *a += b;
        }
        self.allocs += other.allocs;
        self.alloc_bytes += other.alloc_bytes;
    }

    fn sub(&self, other: &Self) -> Self {
        let mut out = *self;
        out.wall_ns = out.wall_ns.saturating_sub(other.wall_ns);
        for (a, b) in out.hw.iter_mut().zip(&other.hw) {
            *a = a.saturating_sub(*b);
        }
        out.allocs = out.allocs.saturating_sub(other.allocs);
        out.alloc_bytes = out.alloc_bytes.saturating_sub(other.alloc_bytes);
        out
    }
}

/// One stage path's totals.
struct Stage {
    parent: Option<usize>,
    name: &'static str,
    calls: u64,
    incl: Counts,
    own: Counts,
    needed_read: u64,
    needed_written: u64,
}

/// An open stage on the stack.
struct Open {
    stage: usize,
    start: Counts,
    children: Counts,
    /// Re-entries of the same name directly inside it (counted as one).
    depth: u32,
}

struct Meter {
    counters: HwCounters,
    epoch: Instant,
    stages: Vec<Stage>,
    stack: Vec<Open>,
    frames: u64,
    /// Mean cost of an empty enter/leave pair.
    probe_pair: Counts,
}

static METER: Mutex<Option<Meter>> = Mutex::new(None);

impl Meter {
    #[inline]
    fn now(&self) -> Counts {
        let sample = self.counters.read();
        Counts {
            wall_ns: self.epoch.elapsed().as_nanos() as u64,
            hw: sample.values,
            allocs: ALLOCS.load(Ordering::Relaxed),
            alloc_bytes: ALLOC_BYTES.load(Ordering::Relaxed),
        }
    }

    fn stage(&mut self, parent: Option<usize>, name: &'static str) -> usize {
        match self
            .stages
            .iter()
            .position(|s| s.parent == parent && s.name == name)
        {
            Some(index) => index,
            None => {
                self.stages.push(Stage {
                    parent,
                    name,
                    calls: 0,
                    incl: Counts::default(),
                    own: Counts::default(),
                    needed_read: 0,
                    needed_written: 0,
                });
                self.stages.len() - 1
            }
        }
    }

    fn enter(&mut self, name: &'static str) {
        let start = self.now();
        if let Some(top) = self.stack.last_mut()
            && self.stages[top.stage].name == name
        {
            top.depth += 1;
            return;
        }
        let parent = self.stack.last().map(|open| open.stage);
        let stage = self.stage(parent, name);
        self.stack.push(Open {
            stage,
            start,
            children: Counts::default(),
            depth: 0,
        });
    }

    fn leave(&mut self, name: &'static str) {
        let end = self.now();
        let Some(at) = self
            .stack
            .iter()
            .rposition(|open| self.stages[open.stage].name == name)
        else {
            // A leave without its enter (a stage timed without a start
            // edge): nothing to close.
            return;
        };
        if at + 1 == self.stack.len() && self.stack[at].depth > 0 {
            self.stack[at].depth -= 1;
            return;
        }
        // Stages left open inside it (an early exit skipped their leave)
        // are dropped; what they measured stays in this one's own counts.
        self.stack.truncate(at + 1);
        let open = self.stack.pop().expect("open stage");
        let incl = end.sub(&open.start);
        let own = incl.sub(&open.children);
        let stage = &mut self.stages[open.stage];
        stage.calls += 1;
        stage.incl.add(&incl);
        stage.own.add(&own);
        if let Some(parent) = self.stack.last_mut() {
            parent.children.add(&incl);
        }
    }

    fn path(&self, mut index: usize) -> String {
        let mut names = vec![self.stages[index].name];
        while let Some(parent) = self.stages[index].parent {
            names.push(self.stages[parent].name);
            index = parent;
        }
        names.reverse();
        names.join("/")
    }
}

fn probe(edge: StageEdge, name: &'static str) {
    let mut guard = METER.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(meter) = guard.as_mut() {
        match edge {
            StageEdge::Enter => meter.enter(name),
            StageEdge::Leave => meter.leave(name),
        }
    }
}

/// Opens the counters on the calling thread (the thread that runs the
/// pipeline) and installs the stage probe. Returns the metrics this machine
/// counts.
pub fn start() -> Result<Vec<Metric>, String> {
    let counters = HwCounters::open()?;
    let metrics = counters.metrics().to_vec();
    let mut meter = Meter {
        counters,
        epoch: Instant::now(),
        stages: Vec::with_capacity(256),
        stack: Vec::with_capacity(64),
        frames: 0,
        probe_pair: Counts::default(),
    };
    // The cost of an empty enter/leave pair, measured in place.
    const PAIRS: u64 = 2000;
    let before = meter.now();
    for _ in 0..PAIRS {
        meter.enter("probe");
        meter.leave("probe");
    }
    let cost = meter.now().sub(&before);
    meter.probe_pair = Counts {
        wall_ns: cost.wall_ns / PAIRS,
        hw: cost.hw.map(|v| v / PAIRS),
        allocs: 0,
        alloc_bytes: 0,
    };
    meter.stages.clear();
    *METER.lock().unwrap_or_else(|e| e.into_inner()) = Some(meter);
    if !stage_probe::install(probe) {
        return Err("a stage probe is already installed".into());
    }
    Ok(metrics)
}

/// Enters a bench-level stage (the same as the pipelines' own boundaries).
pub fn enter(name: &'static str) {
    stage_probe::enter(name);
}

/// Leaves a bench-level stage.
pub fn leave(name: &'static str) {
    stage_probe::leave(name);
}

/// Counts one frame (the table's per-frame columns divide by the frames).
pub fn frame_done() {
    if let Some(meter) = METER.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        meter.frames += 1;
    }
}

/// Adds the analytic bytes stage `name` needs to read and write (the
/// pixels or records it must touch at least once) to the innermost open
/// stage of that name, or to the last closed one directly inside the open
/// stage.
pub fn needed(name: &'static str, read: u64, written: u64) {
    let mut guard = METER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(meter) = guard.as_mut() else {
        return;
    };
    let parent = meter.stack.last().map(|open| open.stage);
    let index = meter
        .stack
        .iter()
        .rev()
        .map(|open| open.stage)
        .find(|&s| meter.stages[s].name == name)
        .unwrap_or_else(|| meter.stage(parent, name));
    meter.stages[index].needed_read += read;
    meter.stages[index].needed_written += written;
}

/// Writes the table: one row per stage path and scope (`self`, `incl`),
/// totals over the run, plus `#` header lines (the machine's metrics, the
/// frames and the cost of one probe pair). Also prints a short per-frame
/// summary to stderr.
pub fn write_csv(path: &str, label: &str) -> std::io::Result<()> {
    let guard = METER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(meter) = guard.as_ref() else {
        return Ok(());
    };
    let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
    let counted: Vec<&str> = meter.counters.metrics().iter().map(|m| m.name()).collect();
    writeln!(out, "# label {label}")?;
    writeln!(out, "# arch {}", std::env::consts::ARCH)?;
    writeln!(out, "# counted {}", counted.join(" "))?;
    writeln!(out, "# frames {}", meter.frames)?;
    write!(out, "# probe_pair wall_ns {}", meter.probe_pair.wall_ns)?;
    for metric in ALL_METRICS {
        write!(
            out,
            " {} {}",
            metric.name(),
            meter.probe_pair.hw[metric as usize]
        )?;
    }
    writeln!(out)?;
    write!(out, "stage,scope,calls,wall_ns")?;
    for metric in ALL_METRICS {
        write!(out, ",{}", metric.name())?;
    }
    writeln!(
        out,
        ",allocs,alloc_bytes,needed_read_bytes,needed_written_bytes"
    )?;
    let frames = meter.frames.max(1) as f64;
    eprintln!(
        "stage metrics ({label}, {}, {} frames; per frame, own):",
        std::env::consts::ARCH,
        meter.frames
    );
    eprintln!(
        "  {:<56} {:>9} {:>11} {:>6} {:>10} {:>10} {:>8}",
        "stage", "ms", "instr", "ipc", "L1 fill B", "DRAM rd B", "allocs"
    );
    for (index, stage) in meter.stages.iter().enumerate() {
        let path = meter.path(index);
        for (scope, counts) in [("self", &stage.own), ("incl", &stage.incl)] {
            write!(out, "{path},{scope},{},{}", stage.calls, counts.wall_ns)?;
            for value in counts.hw {
                write!(out, ",{value}")?;
            }
            writeln!(
                out,
                ",{},{},{},{}",
                counts.allocs, counts.alloc_bytes, stage.needed_read, stage.needed_written
            )?;
        }
        let own = &stage.own;
        let cycles = own.hw[Metric::Cycles as usize] as f64;
        let instr = own.hw[Metric::Instructions as usize] as f64;
        eprintln!(
            "  {:<56} {:>9.4} {:>11.0} {:>6.2} {:>10.0} {:>10.0} {:>8.2}",
            path,
            own.wall_ns as f64 / 1e6 / frames,
            instr / frames,
            if cycles > 0.0 { instr / cycles } else { 0.0 },
            own.hw[Metric::L1dFillLines as usize] as f64 * 64.0 / frames,
            own.hw[Metric::DramReadLines as usize] as f64 * 64.0 / frames,
            own.allocs as f64 / frames,
        );
    }
    out.flush()
}
