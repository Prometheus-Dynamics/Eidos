//! Operation-owned scratch reused by row-executor tasks across calls.
//!
//! The stateful row traversals in [`crate::row_execution`] initialize one
//! state value per Rayon task. When that state owns heap buffers (row rings,
//! column sums), allocating it in the `init` closure costs allocations on
//! every call. A pool kept in the operation hands each task a buffer and takes
//! it back when the task ends, so steady-state calls allocate nothing.
//!
//! The pool never holds more values than were live at once: at most one per
//! concurrently running task, so it is bounded by the Rayon pool size.

use core::ops::{Deref, DerefMut};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_core::sync::{AtomicUsize, Mutex, MutexGuard, Ordering, PoisonError};

/// Free scratch values, handed out by [`WorkerScratchPool::take`] and
/// [`WorkerScratchPool::take_with`].
#[derive(Debug, Default)]
pub struct WorkerScratchPool<T> {
    free: Mutex<Vec<T>>,
    /// Values handed out and not yet returned; changed under the lock.
    taken: AtomicUsize,
}

impl<T: Default> WorkerScratchPool<T> {
    /// A retained value, or a new default one when every value is in use.
    /// It returns to the pool when the guard drops.
    pub fn take(&self) -> PooledScratch<'_, T> {
        let mut free = self.lock();
        let value = free.pop().unwrap_or_default();
        self.taken.fetch_add(1, Ordering::Relaxed);
        drop(free);
        PooledScratch {
            pool: self,
            value: Some(value),
        }
    }
}

impl<T> WorkerScratchPool<T> {
    pub const fn new() -> Self {
        Self {
            free: Mutex::new(Vec::new()),
            taken: AtomicUsize::new(0),
        }
    }

    /// A retained value that `reuse` accepts, or `make()` when none does.
    /// `reuse` must leave an accepted value as `make()` would have built it,
    /// resetting its contents in place; values it rejects, such as ones sized
    /// for other dimensions, are dropped. The value returns to the pool when
    /// the guard drops.
    pub fn take_with(
        &self,
        make: impl FnOnce() -> T,
        mut reuse: impl FnMut(&mut T) -> bool,
    ) -> PooledScratch<'_, T> {
        let mut free = self.lock();
        self.taken.fetch_add(1, Ordering::Relaxed);
        while let Some(mut value) = free.pop() {
            if reuse(&mut value) {
                return PooledScratch {
                    pool: self,
                    value: Some(value),
                };
            }
        }
        drop(free);
        PooledScratch {
            pool: self,
            value: Some(make()),
        }
    }

    /// Makes the pool hold `count` values in all, free or handed out,
    /// building the missing ones with `make`. Before a traversal (or from
    /// its tasks, see [`Self::take_for_task`]) with `count` the worker
    /// count, it covers every task that can run at once, so tasks never
    /// build one mid-call whichever peak concurrency the scheduler reaches.
    pub fn reserve(&self, count: usize, mut make: impl FnMut() -> T) {
        let mut free = self.lock();
        while free.len() + self.taken.load(Ordering::Relaxed) < count {
            free.push(make());
        }
    }

    /// [`Self::take_with`] for the task state of a row traversal. On a Rayon
    /// worker it first [reserves](Self::reserve) one value per worker, so
    /// steady calls allocate nothing; a serial traversal takes one value as
    /// [`Self::take_with`] does.
    pub fn take_for_task(
        &self,
        make: impl Fn() -> T,
        reuse: impl FnMut(&mut T) -> bool,
    ) -> PooledScratch<'_, T> {
        #[cfg(feature = "rayon")]
        if rayon::current_thread_index().is_some() {
            self.reserve(rayon::current_num_threads(), &make);
        }
        self.take_with(make, reuse)
    }

    /// Sums `bytes` over the retained values.
    pub fn retained_bytes(&self, bytes: impl Fn(&T) -> usize) -> usize {
        self.lock().iter().map(bytes).sum()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<T>> {
        self.free.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A scratch value borrowed from a [`WorkerScratchPool`].
pub struct PooledScratch<'a, T> {
    pool: &'a WorkerScratchPool<T>,
    value: Option<T>,
}

impl<T> Deref for PooledScratch<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.value
            .as_ref()
            .expect("pooled scratch is present until drop")
    }
}

impl<T> DerefMut for PooledScratch<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value
            .as_mut()
            .expect("pooled scratch is present until drop")
    }
}

impl<T> Drop for PooledScratch<'_, T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            let mut free = self.pool.lock();
            free.push(value);
            self.pool.taken.fetch_sub(1, Ordering::Relaxed);
        }
    }
}
