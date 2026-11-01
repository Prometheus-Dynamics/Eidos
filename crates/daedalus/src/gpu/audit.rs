//! Resource and copy accounting for the GPU dense path (the allocation and
//! copy audit, `docs/gpu-dense-log.md`).
//!
//! Every buffer or texture the GPU dense code makes goes through
//! [`create`], which counts it; [`creates_after_warm`] is the number made
//! after the node's warm-up finished (the steady state, which should make
//! none). With `EIDOS_GPU_AUDIT=1` each creation also prints its wall time
//! and the memory blocks the device's allocator added for it, and each copy
//! the node makes is summed per kind ([`copied`], [`copy_report`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use super::GpuDevice;

static CREATES: AtomicUsize = AtomicUsize::new(0);
static AFTER_WARM: AtomicUsize = AtomicUsize::new(0);
static WARM: AtomicBool = AtomicBool::new(false);
static LATE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Whether `EIDOS_GPU_AUDIT=1` is set.
pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_AUDIT").is_ok_and(|v| v == "1"))
}

/// Buffers and textures made so far by the GPU dense code (all nodes).
#[doc(hidden)]
pub fn creates() -> usize {
    CREATES.load(Ordering::Relaxed)
}

/// Buffers and textures made after a node's warm-up finished, and their
/// labels (sizes in bytes).
#[doc(hidden)]
pub fn creates_after_warm() -> (usize, Vec<String>) {
    (
        AFTER_WARM.load(Ordering::Relaxed),
        LATE.lock().map(|l| l.clone()).unwrap_or_default(),
    )
}

/// Marks the warm-up finished: later creations count as steady-state ones.
pub(crate) fn mark_warm() {
    WARM.store(true, Ordering::Relaxed);
}

/// Restarts the counts (a bench or test between runs).
#[doc(hidden)]
pub fn reset() {
    CREATES.store(0, Ordering::Relaxed);
    AFTER_WARM.store(0, Ordering::Relaxed);
    WARM.store(false, Ordering::Relaxed);
    if let Ok(mut l) = LATE.lock() {
        l.clear();
    }
    if let Ok(mut c) = COPIES.lock() {
        c.clear();
    }
}

fn blocks(gpu: &GpuDevice) -> (usize, u64) {
    gpu.device
        .generate_allocator_report()
        .map_or((0, 0), |r| (r.blocks.len(), r.total_reserved_bytes))
}

/// Makes one resource with `make`, counting it; with the audit on, prints
/// its wall time and the allocator blocks it added.
pub(crate) fn create<T>(
    gpu: &GpuDevice,
    kind: &str,
    label: &str,
    bytes: u64,
    make: impl FnOnce() -> T,
) -> T {
    CREATES.fetch_add(1, Ordering::Relaxed);
    if WARM.load(Ordering::Relaxed) {
        AFTER_WARM.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut l) = LATE.lock()
            && l.len() < 256
        {
            l.push(format!("{kind} {label} {bytes}"));
        }
    }
    if !on() {
        return make();
    }
    let (b0, r0) = blocks(gpu);
    let tick = Instant::now();
    let made = make();
    let ms = tick.elapsed().as_secs_f64() * 1e3;
    let (b1, r1) = blocks(gpu);
    #[allow(clippy::print_stderr)]
    {
        eprintln!(
            "eidos gpu audit: create {kind} {label} {bytes} B {ms:.3} ms; allocator blocks {b0} -> {b1} (+{:.1} MiB reserved){}",
            (r1.saturating_sub(r0)) as f64 / (1u64 << 20) as f64,
            if WARM.load(Ordering::Relaxed) {
                " AFTER WARM-UP"
            } else {
                ""
            }
        );
    }
    made
}

/// Prints the wall time of a resource's first use (audit on).
pub(crate) fn first_use(label: &dyn std::fmt::Display, since: Instant) {
    if on() {
        #[allow(clippy::print_stderr)]
        {
            eprintln!(
                "eidos gpu audit: first use {label} {:.3} ms",
                since.elapsed().as_secs_f64() * 1e3
            );
        }
    }
}

/// One kind of copy the GPU dense path makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CopyKind {
    /// A CPU copy into a scratch vector before an upload (`grey_scratch`,
    /// packed rect lists).
    CpuScratch,
    /// `queue.write_buffer`: a CPU copy into wgpu's staging, then a GPU
    /// copy into the buffer at the next submission.
    WriteBuffer,
    /// `write_mapped` into a host-mapped buffer: one CPU copy, in place.
    WriteMapped,
    /// `queue.write_texture` (`GpuTexture::write`): the same, into a texture.
    WriteTexture,
    /// A GPU copy (buffer or texture to buffer) queued by the node.
    GpuCopy,
    /// A readback: a GPU copy into a staging buffer, the map, then a CPU
    /// copy out of the mapping.
    Readback,
}

/// Per kind and site: copies, bytes, CPU ms.
type CopyRow = (CopyKind, &'static str, u64, u64, f64);

static COPIES: Mutex<Vec<CopyRow>> = Mutex::new(Vec::new());

/// Adds one copy of `bytes` (made in `since..now` on the CPU) to the
/// report (audit on).
pub(crate) fn copied(kind: CopyKind, site: &'static str, bytes: u64, since: Option<Instant>) {
    if !on() {
        return;
    }
    let ms = since.map_or(0.0, |s| s.elapsed().as_secs_f64() * 1e3);
    if let Ok(mut c) = COPIES.lock() {
        match c.iter_mut().find(|e| e.0 == kind && e.1 == site) {
            Some(e) => {
                e.2 += 1;
                e.3 += bytes;
                e.4 += ms;
            }
            None => c.push((kind, site, 1, bytes, ms)),
        }
    }
}

/// The copies so far: kind, site, count, bytes, CPU ms (audit on).
#[doc(hidden)]
pub fn copy_report() -> Vec<String> {
    let mut c = COPIES.lock().map(|c| c.clone()).unwrap_or_default();
    c.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    c.iter()
        .map(|(k, s, n, b, ms)| format!("{k:?} {s}: {n} copies, {b} B, {ms:.3} ms CPU"))
        .collect()
}
