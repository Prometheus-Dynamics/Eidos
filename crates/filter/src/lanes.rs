//! Row drivers for filter kernels written once over [`U8x`].

use eidos_frame::vector::{F32x, I32x, Lane1, U8x};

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

/// `value.round().clamp(0.0, 255.0) as u8` in 32-bit lanes, exactly.
///
/// Rounding is monotonic, so clamping first changes nothing. On `0..=255`
/// the truncation `t` is exact and so is `value - t`, which is at least
/// `0.5` exactly when rounding half away from zero goes up. `value` must
/// not be NaN.
#[inline(always)]
pub(crate) fn round_to_u8<F: F32x>(value: F) -> F::I32 {
    let clamped = value.max(F::splat(0.0)).min(F::splat(255.0));
    let whole = clamped.to_i32_trunc();
    let fraction = clamped.sub(whole.to_f32());
    // The mask is -1 where the fraction rounds up.
    whole.wrapping_sub(fraction.ge_mask(F::splat(0.5)))
}
