//! Shared ownership, atomics, locks, once-cells and per-thread state, one
//! answer per build. Every Eidos crate takes these from here, so the choice
//! lives in this one module.
//!
//! | Item | With `std` | Without `std` |
//! |---|---|---|
//! | [`Arc`], [`Weak`] | `alloc::sync`'s | the same; `portable-atomic-util`'s on targets without compare-and-swap (Styx's choice) |
//! | atomics (every width, [`AtomicPtr`]), [`fence`], [`compiler_fence`] | `core::sync::atomic` | Styx's (`portable-atomic`: native where the target has them, a fallback for 64-bit ones on 32-bit MCUs) |
//! | [`Mutex`] | `std::sync::Mutex` | a spin lock, with std's `lock() -> LockResult` shape (never poisoned) |
//! | [`OnceLock`] | `std::sync::OnceLock` | `spin::Once` behind std's `OnceLock` API |
//! | [`thread_local!`](crate::thread_local) | `std::thread_local!` | one global value behind a spin lock (no threads) |
//!
//! The spin locks are held for a few instructions (a free list, a lazy
//! table's first build) and never across anything that waits. With feature
//! `portable-atomic` (targets without compare-and-swap), `Arc`, `Weak`, and
//! spin locks go through `portable-atomic` (paired with either a single-core
//! platform assumption or feature `critical-section`).

#[cfg(not(feature = "portable-atomic"))]
pub use alloc::sync::{Arc, Weak};
#[cfg(feature = "portable-atomic")]
pub use portable_atomic_util::{Arc, Weak};

#[cfg(feature = "std")]
pub use core::sync::atomic::{
    AtomicBool, AtomicI8, AtomicI16, AtomicI32, AtomicI64, AtomicIsize, AtomicPtr, AtomicU8,
    AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering, compiler_fence, fence,
};
#[cfg(not(feature = "std"))]
pub use portable_atomic::{
    AtomicBool, AtomicI8, AtomicI16, AtomicI32, AtomicI64, AtomicIsize, AtomicPtr, AtomicU8,
    AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering, compiler_fence, fence,
};

#[cfg(feature = "std")]
pub use std::sync::{LockResult, Mutex, MutexGuard, OnceLock, PoisonError};

#[cfg(not(feature = "std"))]
pub use imp::{LockResult, Mutex, MutexGuard, OnceLock, PoisonError};

#[doc(hidden)]
pub use imp_local::LocalKey;

#[cfg(not(feature = "std"))]
mod imp {
    use core::fmt;

    /// A spin lock with `std::sync::Mutex`'s API. It is never poisoned:
    /// `lock` always returns `Ok`.
    pub struct Mutex<T: ?Sized>(spin::mutex::SpinMutex<T>);

    /// The guard of a held [`Mutex`].
    pub type MutexGuard<'a, T> = spin::mutex::SpinMutexGuard<'a, T>;

    /// `std::sync::LockResult`.
    pub type LockResult<G> = Result<G, PoisonError<G>>;

    /// `std::sync::PoisonError`, for code written against std's API. A spin
    /// lock is never poisoned, so no value of it is ever made.
    pub struct PoisonError<T> {
        guard: T,
    }

    impl<T> PoisonError<T> {
        pub fn into_inner(self) -> T {
            self.guard
        }

        pub fn get_ref(&self) -> &T {
            &self.guard
        }

        pub fn get_mut(&mut self) -> &mut T {
            &mut self.guard
        }
    }

    impl<T> fmt::Debug for PoisonError<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PoisonError").finish_non_exhaustive()
        }
    }

    impl<T> fmt::Display for PoisonError<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("poisoned lock")
        }
    }

    impl<T> Mutex<T> {
        pub const fn new(value: T) -> Self {
            Self(spin::mutex::SpinMutex::new(value))
        }

        pub fn into_inner(self) -> LockResult<T> {
            Ok(self.0.into_inner())
        }
    }

    impl<T: ?Sized> Mutex<T> {
        pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
            Ok(self.0.lock())
        }

        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
            self.0.try_lock()
        }

        pub fn get_mut(&mut self) -> LockResult<&mut T> {
            Ok(self.0.get_mut())
        }
    }

    impl<T: Default> Default for Mutex<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for Mutex<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.0.try_lock() {
                Some(guard) => f.debug_struct("Mutex").field("data", &&*guard).finish(),
                None => f.debug_struct("Mutex").finish_non_exhaustive(),
            }
        }
    }

    /// `std::sync::OnceLock` over `spin::Once`: a value set once, then read
    /// without a lock. Racing initializers spin until the first finishes.
    pub struct OnceLock<T>(spin::Once<T>);

    impl<T> OnceLock<T> {
        pub const fn new() -> Self {
            Self(spin::Once::new())
        }

        pub fn get(&self) -> Option<&T> {
            self.0.get()
        }

        pub fn get_or_init(&self, init: impl FnOnce() -> T) -> &T {
            self.0.call_once(init)
        }

        pub fn set(&self, value: T) -> Result<(), T> {
            let mut value = Some(value);
            self.0.call_once(|| value.take().expect("set once"));
            match value {
                None => Ok(()),
                Some(value) => Err(value),
            }
        }
    }

    impl<T> Default for OnceLock<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T: fmt::Debug> fmt::Debug for OnceLock<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_tuple("OnceLock").field(&self.get()).finish()
        }
    }
}

mod imp_local {
    /// The global value behind [`thread_local!`](crate::thread_local) without
    /// `std`. Without threads there is one value; on a multicore target
    /// callers on different cores share it, serialized by the lock.
    pub struct LocalKey<T>(super::Mutex<T>);

    impl<T> LocalKey<T> {
        #[doc(hidden)]
        pub const fn new(value: T) -> Self {
            Self(super::Mutex::new(value))
        }

        /// Runs `f` with the value, as `std::thread::LocalKey::with`. The
        /// lock is held while `f` runs: `f` must not reach the same key again.
        pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
            let guard = self.0.lock().unwrap_or_else(super::PoisonError::into_inner);
            f(&guard)
        }
    }
}

/// `std::thread_local!` with `std`. Without it, one global value per key
/// behind a spin lock (see [`LocalKey`](crate::sync::LocalKey)); `with` runs its closure with the
/// lock held, so the closure must not reach the same key again. Only the
/// `const { ... }` initializer form is accepted, so both builds take the
/// same declarations.
#[cfg(feature = "std")]
#[macro_export]
macro_rules! thread_local {
    ($($(#[$attr:meta])* $vis:vis static $name:ident: $t:ty = const { $init:expr };)+) => {
        $crate::__private::std_thread_local! {
            $($(#[$attr])* $vis static $name: $t = const { $init };)+
        }
    };
}

/// `std::thread_local!` with `std`. Without it, one global value per key
/// behind a spin lock (see [`LocalKey`](crate::sync::LocalKey)); `with` runs its closure with the
/// lock held, so the closure must not reach the same key again. Only the
/// `const { ... }` initializer form is accepted, so both builds take the
/// same declarations.
#[cfg(not(feature = "std"))]
#[macro_export]
macro_rules! thread_local {
    ($($(#[$attr:meta])* $vis:vis static $name:ident: $t:ty = const { $init:expr };)+) => {
        $($(#[$attr])* $vis static $name: $crate::sync::LocalKey<$t> =
            $crate::sync::LocalKey::new($init);)+
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    crate::thread_local! {
        static COUNT: Cell<u32> = const { Cell::new(0) };
    }

    #[test]
    fn once_lock_sets_once() {
        let once = OnceLock::new();
        assert_eq!(once.get(), None);
        assert_eq!(*once.get_or_init(|| 3), 3);
        assert_eq!(*once.get_or_init(|| 4), 3);
        assert_eq!(once.set(5), Err(5));
    }

    #[test]
    fn mutex_locks() {
        let lock = Mutex::new(vec![1]);
        lock.lock().unwrap_or_else(PoisonError::into_inner).push(2);
        assert_eq!(*lock.lock().unwrap_or_else(PoisonError::into_inner), [1, 2]);
    }

    #[test]
    fn thread_local_holds_state() {
        COUNT.with(|count| count.set(count.get() + 1));
        assert_eq!(COUNT.with(Cell::get), 1);
    }
}
