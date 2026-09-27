//! Row drivers for filter kernels written once over [`U8x`].

use eidos_frame::vector::{Lane1, U8x};

/// One step of a row kernel at column `x`, written once for every lane type.
pub(crate) trait LaneStep {
    fn step<V: U8x>(&mut self, x: usize);
}

/// Runs `kernel` over `start..end` in full `V` registers, then single lanes
/// for the tail. Returns how many columns the full registers covered.
#[inline(always)]
pub(crate) fn run_lanes<V: U8x, K: LaneStep>(kernel: &mut K, start: usize, end: usize) -> usize {
    let mut x = start;
    while x + V::LANES <= end {
        kernel.step::<V>(x);
        x += V::LANES;
    }
    let vector = x.saturating_sub(start);
    while x < end {
        kernel.step::<Lane1>(x);
        x += 1;
    }
    vector
}

/// Loads the register at column `x` of `row`. Kernels call helpers like
/// this rather than closures: closures do not inherit the dispatch entry's
/// target features, so vector code inside them would not inline.
#[inline(always)]
pub(crate) fn load_at<V: U8x>(row: &[u8], x: usize) -> V {
    V::load(&row[x..x + V::LANES])
}
