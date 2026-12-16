//! Which backend wrote an operation's output.
//!
//! One rule for every operation: an operation reports the backend that wrote
//! the majority of its output pixels. Intermediate passes (column sums,
//! histograms, statistics, luma materialization) do not count, so an
//! operation only reports a vector backend when the pass that produces its
//! output is vectorized.
//!
//! [`tally`] scopes a count to one operation call. Kernels that write output
//! call [`note`] with the backend they ran and the pixels they wrote. The
//! count is shared and atomic, and [`crate::row_execution`] carries it onto
//! its Rayon workers, so notes made on any worker are included. Code that
//! spawns its own Rayon work does the same with [`capture`].
//!
//! Without `std` the count is one global value rather than per thread:
//! tallies stay exact on one core; on a multicore target, calls tallied on
//! two cores at once can see each other's notes.

use core::cell::RefCell;

use eidos_core::sync::{Arc, AtomicU64, AtomicUsize, Ordering};

use eidos_core::CvBackendKind;

/// Number of active [`tally_summary`] / [`TallyContext`] scopes across all
/// cores/threads. When `0` (100% of untallied production frames), [`note`] and
/// [`capture`] return in a single relaxed load without touching `CURRENT`'s
/// spinlock or 64-bit atomic counters (critical on 32-bit `no_std` targets).
static ACTIVE_TALLIES: AtomicUsize = AtomicUsize::new(0);

type ActiveTallyGuard = core::mem::DropGuard<(), fn(())>;

#[inline]
fn enter_active_tally() -> ActiveTallyGuard {
    ACTIVE_TALLIES.fetch_add(1, Ordering::Relaxed);
    core::mem::DropGuard::new((), |_| {
        ACTIVE_TALLIES.fetch_sub(1, Ordering::Relaxed);
    })
}

/// Every kind, in id order (`kind as usize` indexes the counts).
const KINDS: [CvBackendKind; 11] = [
    CvBackendKind::Unknown,
    CvBackendKind::Scalar,
    CvBackendKind::ScalarSpecialized,
    CvBackendKind::X86Sse2,
    CvBackendKind::X86Ssse3,
    CvBackendKind::X86Sse41,
    CvBackendKind::X86Avx2,
    CvBackendKind::Neon,
    CvBackendKind::PortableSimd,
    CvBackendKind::Rvv,
    CvBackendKind::NeonArmv7,
];

/// Output pixels written per backend during one operation call.
#[derive(Default)]
struct Counts([AtomicU64; KINDS.len()]);

impl Counts {
    fn add(&self, backend: CvBackendKind, pixels: u64) {
        self.0[backend as usize].fetch_add(pixels, Ordering::Relaxed);
    }

    fn add_all(&self, other: &Self) {
        for (target, source) in self.0.iter().zip(&other.0) {
            target.fetch_add(source.load(Ordering::Relaxed), Ordering::Relaxed);
        }
    }

    fn clear(&mut self) {
        for count in &mut self.0 {
            *count.get_mut() = 0;
        }
    }

    fn total(&self) -> u64 {
        self.0
            .iter()
            .map(|count| count.load(Ordering::Relaxed))
            .sum()
    }

    /// The backend with the most output pixels. Ties go to the earlier,
    /// narrower kind, and an empty count yields `None`.
    fn majority(&self) -> Option<CvBackendKind> {
        let mut best: Option<(CvBackendKind, u64)> = None;
        for kind in KINDS {
            let pixels = self.0[kind as usize].load(Ordering::Relaxed);
            if pixels != 0 && best.is_none_or(|(_, most)| pixels > most) {
                best = Some((kind, pixels));
            }
        }
        best.map(|(kind, _)| kind)
    }
}

/// Finished counts each thread keeps for reuse, enough for tallies nested
/// this deep, so a tallied call does not allocate once warm.
const SPARE_COUNTS: usize = 4;

// Per thread with `std`; without it one global count (no threads to carry
// it across), see `eidos_core::thread_local!`. No closure below reaches the
// key it was given.
eidos_core::thread_local! {
    static CURRENT: RefCell<Option<Arc<Counts>>> = const { RefCell::new(None) };
    static SPARE: RefCell<[Option<Arc<Counts>>; SPARE_COUNTS]> =
        const { RefCell::new([const { None }; SPARE_COUNTS]) };
}

/// A zeroed count: a spare one when this thread has it, else a new one.
fn fresh_counts() -> Arc<Counts> {
    SPARE
        .with(|spare| spare.borrow_mut().iter_mut().find_map(Option::take))
        .unwrap_or_default()
}

/// Keeps `counts` for the next tally on this thread. A count that is still
/// shared (a captured context outlived the call) or that finds no free slot
/// is dropped.
fn recycle(mut counts: Arc<Counts>) {
    let Some(unique) = Arc::get_mut(&mut counts) else {
        return;
    };
    unique.clear();
    SPARE.with(|spare| {
        if let Some(slot) = spare.borrow_mut().iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(counts);
        }
    });
}

/// What one tallied call wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TallySummary {
    /// The backend that wrote the majority of the output pixels, or the
    /// fallback when nothing was noted.
    pub backend: CvBackendKind,
    /// Output pixels noted across all backends.
    pub pixels: u64,
}

/// Runs `work` with a fresh count and returns the backend that wrote the
/// majority of the output pixels noted during it, or `fallback` when nothing
/// was noted. The count also rolls up into any enclosing tally.
pub fn tally<T>(fallback: CvBackendKind, work: impl FnOnce() -> T) -> (T, CvBackendKind) {
    let (value, summary) = tally_summary(fallback, work);
    (value, summary.backend)
}

/// [`tally`], also returning how many output pixels were noted.
pub fn tally_summary<T>(fallback: CvBackendKind, work: impl FnOnce() -> T) -> (T, TallySummary) {
    let _active = enter_active_tally();
    let counts = fresh_counts();
    let outer = CURRENT.with(|current| current.replace(Some(Arc::clone(&counts))));
    let value = work();
    CURRENT.with(|current| *current.borrow_mut() = outer.clone());
    if let Some(outer) = outer {
        outer.add_all(&counts);
    }
    let summary = TallySummary {
        backend: counts.majority().unwrap_or(fallback),
        pixels: counts.total(),
    };
    recycle(counts);
    (value, summary)
}

/// Records that `backend` wrote `pixels` output pixels, for the enclosing
/// [`tally`] if there is one.
#[inline(always)]
pub fn note(backend: CvBackendKind, pixels: usize) {
    if pixels == 0 || ACTIVE_TALLIES.load(Ordering::Relaxed) == 0 {
        return;
    }
    note_active(backend, pixels);
}

// Most image operations open a tally and note each row, so with threads this
// is the usual path. Without them it takes a lock, and stays out of line.
#[cfg_attr(feature = "std", inline)]
#[cfg_attr(not(feature = "std"), cold, inline(never))]
fn note_active(backend: CvBackendKind, pixels: usize) {
    CURRENT.with(|current| {
        if let Some(counts) = current.borrow().as_ref() {
            counts.add(backend, pixels as u64);
        }
    });
}

/// The calling thread's active tally, to carry onto worker threads.
#[derive(Clone, Default)]
pub struct TallyContext(Option<Arc<Counts>>);

/// A captured tally made active by [`TallyContext::enter`].
pub struct TallyTask<'a> {
    captured: Option<&'a Arc<Counts>>,
    local: Option<Arc<Counts>>,
    outer: Option<Arc<Counts>>,
    _active: Option<ActiveTallyGuard>,
}

impl Drop for TallyTask<'_> {
    fn drop(&mut self) {
        let (Some(captured), Some(local)) = (self.captured, self.local.take()) else {
            return;
        };
        CURRENT.with(|current| *current.borrow_mut() = self.outer.take());
        captured.add_all(&local);
        recycle(local);
    }
}

/// Captures the active tally so work run on other threads is counted.
#[inline]
pub fn capture() -> TallyContext {
    if ACTIVE_TALLIES.load(Ordering::Relaxed) == 0 {
        return TallyContext(None);
    }
    TallyContext(CURRENT.with(|current| current.borrow().clone()))
}

impl TallyContext {
    /// Makes the captured tally active on this thread until the returned
    /// guard drops, for a Rayon task that runs many items: notes go to a
    /// count of the task's own, which adds into the captured count once,
    /// when the guard drops. Running each item through [`TallyContext::run`]
    /// instead clones the shared count's reference and adds to it per item,
    /// which contended at about 150 ns an item on four workers.
    pub fn enter(&self) -> TallyTask<'_> {
        let Some(captured) = &self.0 else {
            return TallyTask {
                captured: None,
                local: None,
                outer: None,
                _active: None,
            };
        };
        let active = enter_active_tally();
        let local = fresh_counts();
        let outer = CURRENT.with(|current| current.replace(Some(Arc::clone(&local))));
        TallyTask {
            captured: Some(captured),
            local: Some(local),
            outer,
            _active: Some(active),
        }
    }

    /// Runs `work` on this thread with the captured tally active.
    pub fn run<T>(&self, work: impl FnOnce() -> T) -> T {
        if self.0.is_none() {
            return work();
        }
        let _active = enter_active_tally();
        let outer = CURRENT.with(|current| current.replace(self.0.clone()));
        let value = work();
        CURRENT.with(|current| *current.borrow_mut() = outer);
        value
    }
}

/// Fails to compile when a kind is added without a slot in [`KINDS`].
#[cfg(test)]
const fn kind_slot(kind: CvBackendKind) -> usize {
    match kind {
        CvBackendKind::Unknown
        | CvBackendKind::Scalar
        | CvBackendKind::ScalarSpecialized
        | CvBackendKind::X86Sse2
        | CvBackendKind::X86Ssse3
        | CvBackendKind::X86Sse41
        | CvBackendKind::X86Avx2
        | CvBackendKind::Neon
        | CvBackendKind::PortableSimd
        | CvBackendKind::Rvv
        | CvBackendKind::NeonArmv7 => kind as usize,
    }
}

#[cfg(test)]
mod kind_table_tests {
    #[test]
    fn every_kind_has_its_slot() {
        for (slot, kind) in super::KINDS.into_iter().enumerate() {
            assert_eq!(super::kind_slot(kind), slot);
        }
    }
}
