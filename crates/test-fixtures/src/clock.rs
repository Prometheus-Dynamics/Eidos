//! A clock for tests that check stage timings.

/// Makes stage timings tick in a build without `std`, where they read the
/// platform clock (`eidos_core::time::set_platform_clock`) and are zero when
/// none is set: installs one that advances a microsecond per read. With
/// `std` it does nothing (timings read `std::time::Instant`).
pub fn install_test_clock() {
    #[cfg(not(feature = "std"))]
    {
        use eidos_core::sync::{AtomicU64, Ordering};
        static NOW_NS: AtomicU64 = AtomicU64::new(0);
        eidos_core::time::set_platform_clock(|_| Some(NOW_NS.fetch_add(1_000, Ordering::Relaxed)));
    }
}
