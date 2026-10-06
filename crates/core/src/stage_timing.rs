//! Building blocks of the opt-in stage timers (the `stage-timing` features
//! of the op crates).
//!
//! Every crate with sub-step timers picks one of the two lap clocks by its
//! own feature:
//!
//! ```ignore
//! #[cfg(feature = "stage-timing")]
//! pub(crate) type StageClock = eidos_core::stage_timing::LapClock;
//! #[cfg(not(feature = "stage-timing"))]
//! pub(crate) type StageClock = eidos_core::stage_timing::NoLapClock;
//! ```
//!
//! [`NoLapClock`] is a zero-sized type whose methods are empty and
//! `#[inline(always)]`, so a build without the feature compiles the timer
//! calls to nothing. [`LapClock`] reads [`crate::time::Instant`]: on std
//! `std::time::Instant` (`CLOCK_MONOTONIC` on Linux), without std the
//! platform clock given to Styx, or zero when there is none.
//!
//! Records carry raw `CLOCK_MONOTONIC` nanoseconds ([`monotonic_ns`],
//! [`instant_ns`]), the clock of Styx's capture instants and V4L2
//! timestamps, so stage records, Styx hop records and graph telemetry line
//! up on one timeline, joined by the frame's sequence number and sensor
//! timestamp ([`FrameKey`]).

use crate::time::Instant;
use crate::{FrameLease, FrameMeta};

/// Raw `CLOCK_MONOTONIC` nanoseconds of `instant`.
///
/// On std the `Instant` timeline mapped to the OS clock's nanoseconds
/// (Styx's `CaptureInstant` mapping; on Linux these are `CLOCK_MONOTONIC`'s).
/// Without std the platform clock's nanoseconds, zero without one.
pub fn instant_ns(instant: Instant) -> u64 {
    #[cfg(feature = "std")]
    {
        styx_core::buffer::CaptureInstant::from(instant).as_nanos()
    }
    #[cfg(not(feature = "std"))]
    {
        instant.raw_ns()
    }
}

/// Now, in raw `CLOCK_MONOTONIC` nanoseconds (see [`instant_ns`]).
pub fn monotonic_ns() -> u64 {
    instant_ns(Instant::now())
}

/// What timed code needs of a lap clock, for code shared by timed and
/// untimed callers: [`LapClock`] and [`NoLapClock`] both implement it.
pub trait StageLap {
    fn lap(&mut self, slot: &mut u64);
}

impl StageLap for LapClock {
    #[inline(always)]
    fn lap(&mut self, slot: &mut u64) {
        LapClock::lap(self, slot)
    }
}

impl StageLap for NoLapClock {
    #[inline(always)]
    fn lap(&mut self, slot: &mut u64) {
        let _ = slot;
    }
}

/// The lap clock of a build with stage timers: each [`LapClock::lap`] adds
/// the time since the previous lap (or the start) to a slot.
#[derive(Clone, Copy, Debug)]
pub struct LapClock {
    last: Instant,
}

impl LapClock {
    /// Whether this clock measures anything.
    pub const LIVE: bool = true;

    #[inline(always)]
    pub fn start() -> Self {
        Self {
            last: Instant::now(),
        }
    }

    /// Adds the nanoseconds since the last lap to `slot`.
    #[inline(always)]
    pub fn lap(&mut self, slot: &mut u64) {
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last).as_nanos();
        *slot = slot.saturating_add(elapsed.min(u128::from(u64::MAX)) as u64);
        self.last = now;
    }

    /// Restarts the lap without recording it.
    #[inline(always)]
    pub fn skip(&mut self) {
        self.last = Instant::now();
    }
}

/// The lap clock of a build without stage timers: zero-sized, every method
/// empty.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLapClock;

impl NoLapClock {
    /// Whether this clock measures anything.
    pub const LIVE: bool = false;

    #[inline(always)]
    pub fn start() -> Self {
        Self
    }

    #[inline(always)]
    pub fn lap(&mut self, slot: &mut u64) {
        let _ = slot;
    }

    #[inline(always)]
    pub fn skip(&mut self) {}
}

/// Clock a frame's sensor timestamp is on, as recorded.
pub fn timestamp_clock_name(meta: &FrameMeta) -> Option<&'static str> {
    use styx_core::buffer::TimestampClock;
    meta.clock.map(|clock| match clock {
        TimestampClock::Monotonic => "monotonic",
        TimestampClock::Boottime => "boottime",
        TimestampClock::Realtime => "realtime",
        TimestampClock::StreamRelative => "stream",
    })
}

/// The join key of a frame's records: its driver sequence number and its
/// sensor timestamp (with the clock it is on), from the `FrameLease`
/// metadata. Styx's hop records and Daedalus telemetry use the same key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FrameKey {
    pub sequence: Option<u32>,
    pub timestamp_ns: u64,
    pub clock: Option<&'static str>,
}

impl FrameKey {
    pub fn of(frame: &FrameLease) -> Self {
        Self::of_meta(frame.meta())
    }

    pub fn of_meta(meta: &FrameMeta) -> Self {
        Self {
            sequence: meta.sequence(),
            timestamp_ns: meta.timestamp,
            clock: timestamp_clock_name(meta),
        }
    }
}

/// Scratch reuse of one stage across calls: the capacity in use and how
/// often it grew.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScratchUse {
    /// Heap bytes the stage holds after the last call.
    pub capacity_bytes: usize,
    /// Calls after which the capacity was larger than before (the first
    /// call's growth from nothing included).
    pub growths: u64,
    /// Whether the last call grew it.
    pub grew: bool,
}

impl ScratchUse {
    /// Records the capacity after a call.
    pub fn observe(&mut self, capacity_bytes: usize) {
        self.grew = capacity_bytes > self.capacity_bytes;
        self.growths += u64::from(self.grew);
        self.capacity_bytes = capacity_bytes;
    }
}

/// Frame or plane copies: how many, their bytes and their time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyStats {
    pub count: u64,
    /// Bytes written by the copies (the destination planes).
    pub bytes: u64,
    pub ns: u64,
}

impl CopyStats {
    pub fn add(&mut self, bytes: usize, ns: u64) {
        self.count += 1;
        self.bytes = self.bytes.saturating_add(bytes as u64);
        self.ns = self.ns.saturating_add(ns);
    }

    pub fn merge(&mut self, other: Self) {
        self.count += other.count;
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.ns = self.ns.saturating_add(other.ns);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_lap_clock_is_free_and_records_nothing() {
        assert_eq!(core::mem::size_of::<NoLapClock>(), 0);
        let mut slot = 7;
        let mut clock = NoLapClock::start();
        clock.lap(&mut slot);
        assert_eq!(slot, 7);
    }

    #[test]
    fn scratch_use_counts_growth_events() {
        let mut scratch = ScratchUse::default();
        for capacity in [64, 64, 128, 128, 96] {
            scratch.observe(capacity);
        }
        assert_eq!(scratch.growths, 2);
        assert_eq!(scratch.capacity_bytes, 96);
        assert!(!scratch.grew);
    }

    #[cfg(feature = "std")]
    #[test]
    fn monotonic_ns_is_on_the_os_monotonic_clock() {
        let before = styx_core::buffer::TimestampClock::Monotonic
            .now_ns()
            .expect("monotonic clock");
        let ns = monotonic_ns();
        let after = styx_core::buffer::TimestampClock::Monotonic
            .now_ns()
            .expect("monotonic clock");
        // The Instant mapping is sampled once; allow a little skew.
        assert!(ns + 1_000_000 >= before && ns <= after + 1_000_000);
    }
}
