//! Stage timings: [`Instant`] for every Eidos crate.
//!
//! With `std` it is `std::time::Instant`, unchanged. Without `std` it reads
//! the platform clock the application set with Eidos's own hook
//! ([`set_platform_clock`], monotonic nanoseconds); when none was set,
//! every instant is zero and every duration is zero. Nothing has to be set:
//! timings are diagnostics, and the operations never read the clock for
//! their results.

pub use core::time::Duration;

/// Clock domain for platform timestamps (kept for `no_std` platform clock hooks;
/// Styx `next` frame timestamps are always `CLOCK_MONOTONIC` nanoseconds).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimestampClock {
    Monotonic,
    Boottime,
    Realtime,
    StreamRelative,
}

/// Platform clock callback returning nanoseconds for the requested clock, or `None`.
pub type PlatformClock = fn(TimestampClock) -> Option<u64>;

static PLATFORM_CLOCK: crate::sync::Mutex<Option<PlatformClock>> = crate::sync::Mutex::new(None);

/// Registers the platform clock used by [`Instant::now`] in `no_std` builds.
pub fn set_platform_clock(clock: PlatformClock) {
    if let Ok(mut guard) = PLATFORM_CLOCK.lock() {
        *guard = Some(clock);
    }
}

impl TimestampClock {
    /// Current timestamp on this clock in nanoseconds, from the registered platform clock.
    pub fn now_ns(self) -> Option<u64> {
        let clock = PLATFORM_CLOCK.lock().ok().and_then(|g| *g)?;
        clock(self)
    }
}

#[cfg(feature = "std")]
pub use std::time::Instant;

#[cfg(not(feature = "std"))]
pub use imp::Instant;

#[cfg(not(feature = "std"))]
mod imp {
    use super::{Duration, TimestampClock};

    /// A monotonic instant from the platform clock (`set_platform_clock`),
    /// or zero when the platform has none. The subset of
    /// `std::time::Instant`'s API Eidos uses.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Instant(u64);

    impl Instant {
        /// Now, on the platform's monotonic clock; zero without one.
        pub fn now() -> Self {
            Self(TimestampClock::Monotonic.now_ns().unwrap_or(0))
        }

        /// Time since this instant; zero without a platform clock.
        pub fn elapsed(&self) -> Duration {
            Self::now().saturating_duration_since(*self)
        }

        pub fn duration_since(&self, earlier: Self) -> Duration {
            self.saturating_duration_since(earlier)
        }

        pub fn saturating_duration_since(&self, earlier: Self) -> Duration {
            Duration::from_nanos(self.0.saturating_sub(earlier.0))
        }

        /// The platform clock's nanoseconds of this instant.
        pub fn raw_ns(&self) -> u64 {
            self.0
        }

        pub fn checked_duration_since(&self, earlier: Self) -> Option<Duration> {
            self.0.checked_sub(earlier.0).map(Duration::from_nanos)
        }
    }
}
