//! Capped exponential backoff for a subsystem that failed and is tried again.
//!
//! A failing subsystem never gives up: the node serves its fallback (the CPU
//! path, a fresh volume) and tries the failed part again after
//! [`Retry::FIRST_MS`], doubling each time up to [`Retry::CAP_MS`]. Nothing
//! here waits or allocates: a tick asks [`Retry::due`] with its clock (the
//! node's stream time, nanoseconds) and moves on when the answer is no.
//!
//! A clock that goes backwards (a new stream, a replay started over) makes a
//! retry due at once rather than leaving it waiting for a time that will not
//! come back.

/// The backoff of one subsystem: idle (nothing failing), or failing with the
/// time of the next try.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retry {
    /// Failures in a row (0: not failing).
    failures: u32,
    /// The clock of the last failure, and the next try's.
    failed_ns: i64,
    next_ns: i64,
}

impl Retry {
    /// The first wait after a failure, milliseconds.
    pub const FIRST_MS: i64 = 250;
    /// The longest wait between tries, milliseconds.
    pub const CAP_MS: i64 = 8000;

    pub const fn new() -> Self {
        Self {
            failures: 0,
            failed_ns: 0,
            next_ns: 0,
        }
    }

    /// Whether the subsystem is failing (a try is pending).
    pub fn failing(&self) -> bool {
        self.failures > 0
    }

    /// Failures in a row so far (0 once recovered).
    pub fn failures(&self) -> u32 {
        self.failures
    }

    /// The wait after `failures` failures in a row, milliseconds: 250, 500,
    /// 1000, ... capped at [`Self::CAP_MS`].
    pub fn delay_ms(failures: u32) -> i64 {
        let doublings = failures.saturating_sub(1).min(16);
        (Self::FIRST_MS << doublings).min(Self::CAP_MS)
    }

    /// Records a failure at `now_ns`; returns the wait before the next try,
    /// milliseconds.
    pub fn failed(&mut self, now_ns: i64) -> i64 {
        self.failures = self.failures.saturating_add(1);
        let delay = Self::delay_ms(self.failures);
        self.failed_ns = now_ns;
        self.next_ns = now_ns.saturating_add(delay * 1_000_000);
        delay
    }

    /// Whether a try may run at `now_ns`: always when not failing, else once
    /// the wait has passed (or the clock went back).
    pub fn due(&self, now_ns: i64) -> bool {
        self.failures == 0 || now_ns >= self.next_ns || now_ns < self.failed_ns
    }

    /// Records a success; returns whether it ends a failure (a recovery).
    pub fn recovered(&mut self) -> bool {
        let was = self.failing();
        *self = Self::new();
        was
    }
}

#[cfg(test)]
mod tests {
    use super::Retry;

    const MS: i64 = 1_000_000;

    #[test]
    fn the_wait_doubles_to_its_cap() {
        let waits: Vec<i64> = (1..=8).map(Retry::delay_ms).collect();
        assert_eq!(waits, [250, 500, 1000, 2000, 4000, 8000, 8000, 8000]);
        assert_eq!(Retry::delay_ms(u32::MAX), Retry::CAP_MS);
        assert!((5000..=10_000).contains(&Retry::CAP_MS));
    }

    #[test]
    fn a_retry_is_due_after_its_wait_and_never_given_up() {
        let mut retry = Retry::new();
        assert!(retry.due(0) && !retry.failing());
        let mut now = 1_000 * MS;
        for n in 1..=40u32 {
            let wait = retry.failed(now);
            assert_eq!(wait, Retry::delay_ms(n));
            assert!(!retry.due(now + wait * MS - 1));
            now += wait * MS;
            assert!(retry.due(now), "try {n} is never due");
        }
        assert_eq!(retry.failures(), 40);
        assert!(retry.recovered());
        assert!(!retry.recovered());
        assert!(retry.due(0));
    }

    #[test]
    fn a_clock_going_back_makes_the_retry_due() {
        let mut retry = Retry::new();
        retry.failed(10_000 * MS);
        assert!(!retry.due(10_100 * MS));
        assert!(retry.due(5 * MS));
    }
}
