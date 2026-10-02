//! Op-owned pools of worker-local scratch.
//!
//! Row-executor tasks each need their own ring or window buffers. Taking
//! them from a pool the operation owns, instead of building them in the
//! task's `init`, makes steady-state calls allocation-free; see
//! [`eidos_frame::worker_scratch`].

use eidos_frame::worker_scratch::{PooledScratch, WorkerScratchPool};

/// Worker-local scratch a pool can reset in place instead of rebuilding.
pub(crate) trait Reusable: Sized {
    /// What the scratch is sized for.
    type Shape: Copy;

    fn build(shape: Self::Shape) -> Self;

    /// Makes `self` behave as [`Reusable::build`]'s value for `shape` does,
    /// or returns `false` when it was sized for another shape. Row tags go
    /// back to "empty"; rows the tags guard and per-row workspaces keep
    /// their stale bytes, which every user writes before it reads them, so
    /// no reset zeroes a whole buffer.
    fn reset(&mut self, shape: Self::Shape) -> bool;
}

/// The task-state `init` of a row traversal that may run on Rayon: scratch
/// for `shape` from `pool`, which on Rayon first holds scratch for every
/// worker so no task allocates (see [`WorkerScratchPool::take_for_task`]).
pub(crate) fn task_scratch<'a, T: Reusable + Send>(
    pool: &'a WorkerScratchPool<T>,
    shape: T::Shape,
) -> impl Fn() -> PooledScratch<'a, T> + Sync + 'a
where
    T::Shape: Sync,
{
    move || pool.take_for_task(|| T::build(shape), |scratch| scratch.reset(shape))
}

/// Resets `buffer` to `len` copies of `value` when it already has that
/// length; for tag rows in [`Reusable::reset`].
pub(crate) fn refill<T: Copy>(buffer: &mut [T], len: usize, value: T) -> bool {
    if buffer.len() != len {
        return false;
    }
    buffer.fill(value);
    true
}

/// Whether a tag-guarded or per-row buffer was sized for `len`.
pub(crate) fn fits<T>(buffer: &[T], len: usize) -> bool {
    buffer.len() == len
}
