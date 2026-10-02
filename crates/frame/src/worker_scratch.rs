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

use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, PoisonError};

/// Free scratch values, handed out by [`WorkerScratchPool::take`] and
/// [`WorkerScratchPool::take_with`].
#[derive(Debug, Default)]
pub struct WorkerScratchPool<T> {
    free: Mutex<Vec<T>>,
}

impl<T: Default> WorkerScratchPool<T> {
    /// A retained value, or a new default one when every value is in use.
    /// It returns to the pool when the guard drops.
    pub fn take(&self) -> PooledScratch<'_, T> {
        let value = self.lock().pop().unwrap_or_default();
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

    /// Retains at least `count` free values, building the missing ones with
    /// `make`. Called before a traversal while no value is out, it covers
    /// every task that can run at once, so tasks never build one mid-call
    /// whichever peak concurrency the scheduler reaches.
    pub fn reserve(&self, count: usize, mut make: impl FnMut() -> T) {
        let mut free = self.lock();
        while free.len() < count {
            free.push(make());
        }
    }

    /// Sums `bytes` over the retained values.
    pub fn retained_bytes(&self, bytes: impl Fn(&T) -> usize) -> usize {
        self.lock().iter().map(bytes).sum()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<T>> {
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
            self.pool.lock().push(value);
        }
    }
}
