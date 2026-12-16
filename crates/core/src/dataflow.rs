//! Data-flow counters of the tag path, for the `dataflow_audit` bench.
//!
//! With the `dataflow-counters` feature every hook adds to
//! `C[pass][sub][index]`; the pass and sub-stage are set by the tracked
//! detector around each search and decode stage. Sample reads on the
//! registered full-resolution plane also mark the 64-byte lines they touch,
//! per sub-stage. Without the feature (the default) every hook is an empty
//! inline function and [`ENABLED`] is false, so the hooks cost nothing.
#![allow(missing_docs)]

/// The counters are compiled in (`dataflow-counters`).
pub const ENABLED: bool = cfg!(feature = "dataflow-counters");

pub const PASSES: usize = 8;
pub const SUBS: usize = 4;
pub const N: usize = 20;

pub const P_NONE: usize = 0;
pub const P_FULL: usize = 1;
pub const P_COARSE: usize = 2;
pub const P_WINDOWS: usize = 3;
pub const P_RECOVERY: usize = 4;
pub const P_PROBATION: usize = 5;
pub const P_FINE_WINDOWS: usize = 6;
pub const P_FINE_BAND: usize = 7;

pub const S_SEARCH: usize = 0;
pub const S_DECODE: usize = 1;
pub const S_VALIDATE: usize = 2;
pub const S_REFINE: usize = 3;

pub const CALLS: usize = 0;
pub const PIX: usize = 1;
pub const RUNS: usize = 2;
pub const FG: usize = 3;
pub const COMPS: usize = 4;
pub const KEPT: usize = 5;
pub const KEPT_RUNS: usize = 6;
pub const PAINT_PX: usize = 7;
pub const PLANE_BYTES: usize = 8;
pub const CONTOURS: usize = 9;
pub const POINTS: usize = 10;
pub const TRIES: usize = 11;
pub const L0_BYTES: usize = 12;
pub const OTHER_BYTES: usize = 13;
pub const JOIN_BYTES: usize = 14;
pub const SAMPLES: usize = 15;
pub const REJ: usize = 16;
pub const BORDER_REJ: usize = 17;
pub const CORR_REJ: usize = 18;
pub const WEAK: usize = 19;

#[cfg(not(feature = "dataflow-counters"))]
mod off {
    #[inline(always)]
    pub fn set_pass(_: usize) {}
    #[inline(always)]
    pub fn pass() -> usize {
        0
    }
    #[inline(always)]
    pub fn set_sub(_: usize) {}
    #[inline(always)]
    pub fn add(_: usize, _: u64) {}
    #[inline(always)]
    pub fn add_with(_: usize, _: impl FnOnce() -> u64) {}
    #[inline(always)]
    pub fn push_box(_: u32, _: u32, _: u32, _: u32) {}
    #[inline(always)]
    pub fn register_plane(_: &[u8]) {}
    #[inline(always)]
    pub fn touch(_: *const u8, _: usize) {}
    #[inline(always)]
    pub fn touch_at(_: &[u8], _: usize, _: usize) {}
}
#[cfg(not(feature = "dataflow-counters"))]
pub use off::*;

#[cfg(feature = "dataflow-counters")]
pub use on::*;

#[cfg(feature = "dataflow-counters")]
mod on {
    use super::*;
    use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

    pub static PASS: AtomicUsize = AtomicUsize::new(0);
    pub static SUB: AtomicUsize = AtomicUsize::new(0);
    pub static C: [[[AtomicU64; N]; SUBS]; PASSES] =
        [const { [const { [const { AtomicU64::new(0) }; N] }; SUBS] }; PASSES];

    const LINE_WORDS: usize = 4096;
    static LINES: [[AtomicU64; LINE_WORDS]; SUBS] =
        [const { [const { AtomicU64::new(0) }; LINE_WORDS] }; SUBS];
    static BASE: AtomicUsize = AtomicUsize::new(0);
    static LEN: AtomicUsize = AtomicUsize::new(0);

    /// Kept (traced) component boxes of the full and coarse level searches,
    /// packed `min_x | min_y << 16 | max_x << 32 | max_y << 48`.
    pub const MAX_BOXES: usize = 1 << 16;
    pub static BOXES: [[AtomicU64; MAX_BOXES]; 2] =
        [const { [const { AtomicU64::new(0) }; MAX_BOXES] }; 2];
    pub static BOX_N: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

    #[inline(always)]
    pub fn set_pass(pass: usize) {
        PASS.store(pass, Relaxed);
    }

    #[inline(always)]
    pub fn pass() -> usize {
        PASS.load(Relaxed)
    }

    #[inline(always)]
    pub fn set_sub(sub: usize) {
        SUB.store(sub, Relaxed);
    }

    #[inline(always)]
    pub fn add(index: usize, value: u64) {
        C[PASS.load(Relaxed)][SUB.load(Relaxed)][index].fetch_add(value, Relaxed);
    }

    #[inline(always)]
    pub fn add_with(index: usize, value: impl FnOnce() -> u64) {
        add(index, value());
    }

    /// A kept component box of the current pass (full or coarse only).
    #[inline(always)]
    pub fn push_box(min_x: u32, min_y: u32, max_x: u32, max_y: u32) {
        let slot = match PASS.load(Relaxed) {
            P_FULL => 0,
            P_COARSE => 1,
            _ => return,
        };
        let n = BOX_N[slot].fetch_add(1, Relaxed);
        if n < MAX_BOXES {
            let packed = u64::from(min_x as u16)
                | u64::from(min_y as u16) << 16
                | u64::from(max_x as u16) << 32
                | u64::from(max_y as u16) << 48;
            BOXES[slot][n].store(packed, Relaxed);
        }
    }

    /// The full-resolution plane whose sample reads count as L0 bytes.
    pub fn register_plane(data: &[u8]) {
        BASE.store(data.as_ptr() as usize, Relaxed);
        LEN.store(data.len(), Relaxed);
    }

    /// `n` bytes read at `ptr` by a sampler.
    #[inline(always)]
    pub fn touch(ptr: *const u8, n: usize) {
        let base = BASE.load(Relaxed);
        let addr = ptr as usize;
        if addr >= base && addr + n <= base + LEN.load(Relaxed) {
            add(L0_BYTES, n as u64);
            let sub = SUB.load(Relaxed);
            let (first, last) = ((addr - base) / 64, (addr - base + n - 1) / 64);
            for line in first..=last {
                if line / 64 < LINE_WORDS {
                    LINES[sub][line / 64].fetch_or(1 << (line % 64), Relaxed);
                }
            }
        } else {
            add(OTHER_BYTES, n as u64);
        }
    }

    /// `n` bytes read at `data[offset..]` by a sampler.
    #[inline(always)]
    pub fn touch_at(data: &[u8], offset: usize, n: usize) {
        touch(data.as_ptr().wrapping_add(offset), n);
    }

    /// Distinct 64-byte L0 lines touched per sub-stage since the last reset, and
    /// by any sub-stage.
    pub fn lines_touched() -> ([u64; SUBS], u64) {
        let mut per = [0u64; SUBS];
        let mut any = 0u64;
        for word in 0..LINE_WORDS {
            let mut union = 0u64;
            for (sub, count) in per.iter_mut().enumerate() {
                let bits = LINES[sub][word].load(Relaxed);
                *count += u64::from(bits.count_ones());
                union |= bits;
            }
            any += u64::from(union.count_ones());
        }
        (per, any)
    }

    pub fn reset() {
        for pass in &C {
            for sub in pass {
                for counter in sub {
                    counter.store(0, Relaxed);
                }
            }
        }
        for sub in &LINES {
            for word in sub {
                word.store(0, Relaxed);
            }
        }
        for n in &BOX_N {
            n.store(0, Relaxed);
        }
        set_pass(P_NONE);
        set_sub(S_SEARCH);
    }
}
