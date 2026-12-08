//! A counting allocator for the allocation tests: a test binary installs
//! it with `#[global_allocator]` and counts the heap allocations a call makes
//! on its thread.
//!
//! Every test in such a binary holds [`exclusive`] for its whole run, and
//! [`allocations_during`] refuses to count without it;
//! `scripts/check-alloc-exclusive.sh` refuses a test that does not take it.
//! A test running beside a counted one can change what the counted thread
//! allocates: Styx's frame owners and the stages' level cache are
//! process-wide pools, and a test on another thread that drains or evicts
//! them puts a refill on the counted thread, on a tick the scheduler picks
//! (FRAME-REF-ALLOC-FLAKE).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

static EXCLUSIVE: Mutex<()> = Mutex::new(());
static HELD: AtomicBool = AtomicBool::new(false);

/// This binary's tests one at a time: held from the first line of every test
/// in a binary that installs [`CountingAllocator`], to its end.
pub type Exclusive = core::mem::DropGuard<MutexGuard<'static, ()>, fn(MutexGuard<'static, ()>)>;

/// Waits for the other tests of this binary to finish, and keeps them out
/// until the returned guard drops.
pub fn exclusive() -> Exclusive {
    let guard = EXCLUSIVE.lock().unwrap_or_else(PoisonError::into_inner);
    HELD.store(true, Ordering::Release);
    core::mem::DropGuard::new(guard, |g| {
        // Cleared before the mutex guard is released.
        HELD.store(false, Ordering::Release);
        drop(g);
    })
}

/// Heap allocation calls made by `call` on this thread (zero unless the
/// binary installed [`CountingAllocator`]). Panics unless a test holds
/// [`exclusive`].
pub fn allocations_during<R>(call: impl FnOnce() -> R) -> (u64, R) {
    assert!(
        HELD.load(Ordering::Acquire),
        "allocations_during outside common::alloc::exclusive(): another test may refill a shared pool on this thread"
    );
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    let result = call();
    COUNTING.with(|counting| counting.set(false));
    (ALLOCATIONS.with(Cell::get), result)
}
